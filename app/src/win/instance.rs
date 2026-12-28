//! One window by default: a new process hands its command line to a running one (`handover.rs` has the message).
//!
//! Every process owns an invisible message-only window, found by its class name. `WM_COPYDATA` carries the request there and the answer back.
//! A named mutex, held only while looking for such a window or creating one, makes one of several simultaneous starts the first.

use std::cell::RefCell;
use std::ffi::c_void;
use std::process::Command;
use std::rc::Rc;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, HANDLE, HLOCAL, HWND, LPARAM, LRESULT, LocalFree, WPARAM};
use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::System::Threading::{CreateMutexW, GetCurrentProcess, OpenProcessToken, ReleaseMutex, WaitForSingleObject};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, CreateWindowExW, DefWindowProcW, DestroyWindow, FindWindowExW, GWLP_USERDATA, GetLastActivePopup, GetWindowLongPtrW, GetWindowThreadProcessId, HWND_MESSAGE, IsIconic, RegisterClassW, SMTO_ABORTIFHUNG, SW_RESTORE,
    SendMessageTimeoutW, SetForegroundWindow, SetWindowLongPtrW, ShowWindow, WINDOW_EX_STYLE, WINDOW_STYLE, WM_COPYDATA, WNDCLASSW,
};
use windows::core::{HSTRING, PCWSTR, PWSTR, Result};

use crate::handover::{MAX_BYTES, Request, enqueue};

/// Must differ from other apps and from upstream: see `.claude/rules/app-identity.md`.
const NAME: &str = "MithunWijayasiri.PicPic.Instance";
/// `COPYDATASTRUCT.dwData` of our messages. Change it with the message format: an old window then declines instead of misreading.
const MESSAGE: usize = 0x5069_6301;
/// The answer to an accepted request. A window that does not know the message answers 0.
const ACCEPTED: isize = 1;
/// How long a running window has to answer.
const ANSWER_MS: u32 = 2000;
/// An answer given this close to the deadline could arrive too late: the picture would open twice.
const ANSWER_MARGIN_MS: u64 = 200;
/// After this long the new process stops asking further windows.
const ASK_ALL: Duration = Duration::from_secs(5);
/// The lock is held for a moment only. Waiting longer means that something is wrong: going on without it risks a second window, not a lost file.
const LOCK_MS: u32 = 2000;

/// What the running window does with requests.
struct Handler {
    accepts: Box<dyn Fn(&Request) -> bool>,
    run: Box<dyn Fn(Request)>,
}

thread_local! {
    static HANDLER: RefCell<Option<Rc<Handler>>> = const { RefCell::new(None) };
    /// Accepted, not run yet.
    static QUEUE: RefCell<Vec<Request>> = const { RefCell::new(Vec::new()) };
    static RECEIVER: RefCell<Option<Receiver>> = const { RefCell::new(None) };
}

fn user_sid() -> Result<String> {
    // SAFETY: the buffer is aligned for TOKEN_USER and as large as Windows is told; the SID points into it and is read before it goes.
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)?;
        // TOKEN_USER and the longest SID (68 bytes) fit.
        let mut buffer = [0u64; 32];
        let mut length = 0;
        let read = GetTokenInformation(token, TokenUser, Some(buffer.as_mut_ptr().cast()), size_of_val(&buffer) as u32, &mut length);
        let _ = CloseHandle(token);
        read?;
        let mut text = PWSTR::null();
        ConvertSidToStringSidW((*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid, &mut text)?;
        let sid = text.to_string();
        LocalFree(Some(HLOCAL(text.0.cast())));
        Ok(sid?)
    }
}

/// Name of the window class and of the mutex. Windows keeps both apart per logon session (message-only windows belong to a desktop, `Local\`
/// to a session); the SID keeps apart two users on one desktop ("Run as different user").
fn instance_name() -> Result<String> {
    let name = format!("{NAME}.{}", user_sid()?);
    #[cfg(feature = "e2e")]
    let name = crate::e2e::private_name(name);
    Ok(name)
}

/// The named mutex, released on drop.
struct Lock(HANDLE);

impl Lock {
    /// None when it cannot be had: see `LOCK_MS`.
    fn take(name: &str) -> Option<Self> {
        // SAFETY: plain calls on a handle owned by the returned value.
        unsafe {
            let handle = CreateMutexW(None, false, &HSTRING::from(format!(r"Local\{name}"))).inspect_err(|e| eprintln!("cannot open the instance lock: {e}")).ok()?;
            // An abandoned mutex (its owner crashed) is owned too.
            let result = WaitForSingleObject(handle, LOCK_MS);
            if result == windows::Win32::Foundation::WAIT_OBJECT_0 || result == windows::Win32::Foundation::WAIT_ABANDONED {
                return Some(Self(handle));
            }
            let _ = CloseHandle(handle);
            None
        }
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        // SAFETY: the mutex is owned by this thread since `take`.
        unsafe {
            let _ = ReleaseMutex(self.0);
            let _ = CloseHandle(self.0);
        }
    }
}

/// The message-only window of this process, destroyed on drop.
struct Receiver(HWND);

impl Receiver {
    fn create(class: &HSTRING) -> Result<Self> {
        // SAFETY: the class name outlives both calls and the window procedure is a plain function.
        unsafe {
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(receive),
                lpszClassName: PCWSTR(class.as_ptr()),
                ..Default::default()
            });
            let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), class, PCWSTR::null(), WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, None, None)?;
            let receiver = Self(hwnd);
            receiver.mark_used();
            Ok(receiver)
        }
    }

    /// The time goes into the window, where the next process reads it.
    fn mark_used(&self) {
        // SAFETY: the window belongs to this thread; nothing else uses its user data.
        unsafe { SetWindowLongPtrW(self.0, GWLP_USERDATA, GetTickCount64() as isize) };
    }
}

impl Drop for Receiver {
    fn drop(&mut self) {
        // SAFETY: created by this thread.
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

/// The windows of the running processes, the one used last first.
fn receivers(class: &HSTRING) -> Vec<HWND> {
    let mut found = Vec::new();
    // SAFETY: plain queries; a window that goes away meanwhile only ends the walk.
    unsafe {
        while let Ok(hwnd) = FindWindowExW(Some(HWND_MESSAGE), found.last().copied(), class, PCWSTR::null()) {
            found.push(hwnd);
        }
        found.sort_by_key(|&hwnd| std::cmp::Reverse(GetWindowLongPtrW(hwnd, GWLP_USERDATA)));
    }
    found
}

/// Asks one running window. False when it declines, does not answer in time or cannot be reached: Windows blocks messages to a process that runs as administrator.
fn hand_over(target: HWND, request: &Request) -> bool {
    // SAFETY: `bytes` and `data` outlive the call, and Windows copies them into the other process.
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(target, Some(&mut pid));
        // This process was just started by the user, so it may pass on the right to come to the front. Without it the taskbar button flashes.
        let _ = AllowSetForegroundWindow(pid);
        let mut bytes = request.encode(GetTickCount64() + u64::from(ANSWER_MS));
        let data = COPYDATASTRUCT {
            dwData: MESSAGE,
            cbData: bytes.len() as u32,
            lpData: bytes.as_mut_ptr().cast(),
        };
        let mut answer = 0;
        let sent = SendMessageTimeoutW(target, WM_COPYDATA, WPARAM(0), LPARAM(std::ptr::from_ref(&data) as isize), SMTO_ABORTIFHUNG, ANSWER_MS, Some(&mut answer));
        sent.0 != 0 && answer as isize == ACCEPTED
    }
}

/// True when a running window took `request`: the caller exits. Otherwise this process is an instance of its own from now on, and later ones find it.
/// `request` is None when it must be, whatever runs.
pub fn hand_over_or_claim(request: Option<&Request>) -> bool {
    let name = match instance_name() {
        Ok(name) => name,
        Err(e) => {
            eprintln!("cannot name this instance, it stays on its own: {e}");
            return false;
        }
    };
    let class = HSTRING::from(&name);
    let start = Instant::now();
    let mut asked = Vec::new();
    loop {
        let next = {
            let _lock = Lock::take(&name);
            // Again after each refusal: of several processes refused at once, one opens the window and the others find it.
            let next = request.filter(|_| start.elapsed() < ASK_ALL).and_then(|r| Some((r, receivers(&class).into_iter().find(|w| !asked.contains(w))?)));
            if next.is_none() {
                match Receiver::create(&class) {
                    Ok(receiver) => RECEIVER.set(Some(receiver)),
                    Err(e) => eprintln!("cannot listen for other instances: {e}"),
                }
            }
            next
        };
        // Asked without the lock: nobody waits for an answer while holding it.
        let Some((request, target)) = next else { return false };
        if hand_over(target, request) {
            return true;
        }
        asked.push(target);
    }
}

/// The window was activated: later processes ask the one used last first.
pub fn mark_used() {
    RECEIVER.with_borrow(|r| {
        if let Some(receiver) = r {
            receiver.mark_used();
        }
    });
}

/// From now on `accepts` answers other processes, and `run` gets what it accepted, from the event loop. Requests that came during the start run first.
pub fn serve(accepts: impl Fn(&Request) -> bool + 'static, run: impl Fn(Request) + 'static) {
    HANDLER.set(Some(Rc::new(Handler { accepts: Box::new(accepts), run: Box::new(run) })));
    run_queue_later();
}

fn run_queue_later() {
    // Fails before Slint is up (`serve` runs the queue then) and after the event loop (`stop` returns it).
    let _ = slint::invoke_from_event_loop(|| {
        let Some(handler) = HANDLER.with_borrow(Clone::clone) else { return };
        for request in QUEUE.take() {
            (handler.run)(request);
        }
    });
}

/// After the event loop: no request is accepted any more. Those accepted and not run get a new process.
pub fn stop() {
    drop(RECEIVER.take());
    HANDLER.set(None);
    QUEUE.take().iter().for_each(relaunch);
}

/// Starts PicPic again for a request this window accepted but can no longer run.
pub fn relaunch(request: &Request) {
    let started = std::env::current_exe().and_then(|exe| Command::new(exe).args(request.argument()).spawn());
    if let Err(e) = started {
        eprintln!("cannot start another window: {e}");
    }
}

/// Brings the window to the front with the keyboard focus. Maximized and fullscreen stay: a minimized window comes back as it was.
pub fn activate(hwnd: HWND) {
    // SAFETY: plain calls on the app's own window.
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        // An open native dialog blocks the window: the focus belongs to the dialog.
        let _ = SetForegroundWindow(GetLastActivePopup(hwnd));
    }
}

/// Decides at once, as another process waits for the answer; the request itself runs later, from the event loop.
fn answer(request: Request) -> bool {
    // Still starting: nothing is open that could be lost.
    let accepted = HANDLER.with_borrow(Clone::clone).is_none_or(|h| (h.accepts)(&request));
    if accepted {
        QUEUE.with_borrow_mut(|queue| enqueue(queue, request));
        run_queue_later();
    }
    accepted
}

/// The request in a `WM_COPYDATA` of ours whose sender still waits.
///
/// # Safety
/// `data` is null or points to a `COPYDATASTRUCT` that Windows marshalled.
unsafe fn read(data: *const COPYDATASTRUCT) -> Option<Request> {
    // SAFETY: Windows copied `cbData` bytes to `lpData`; both stay valid while the message is handled.
    let bytes = unsafe {
        let data = data.as_ref().filter(|d| d.dwData == MESSAGE && !d.lpData.is_null() && d.cbData as usize <= MAX_BYTES)?;
        std::slice::from_raw_parts(data.lpData.cast_const().cast::<u8>(), data.cbData as usize)
    };
    let (deadline, request) = Request::decode(bytes)?;
    let now = unsafe { GetTickCount64() };
    (now.saturating_add(ANSWER_MARGIN_MS) < deadline).then_some(request)
}

unsafe extern "system" fn receive(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg != WM_COPYDATA {
        // SAFETY: the arguments are the ones Windows gave.
        return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
    }
    let request = unsafe { read(lparam.0 as *const c_void as *const COPYDATASTRUCT) };
    LRESULT(if request.is_some_and(answer) { ACCEPTED } else { 0 })
}
