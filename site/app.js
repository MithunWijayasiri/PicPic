(() => {
  "use strict";

  const header = document.getElementById("nav");
  const menuBtn = document.getElementById("menuBtn");
  const mobileMenu = document.getElementById("mobileMenu");
  if (!header || !menuBtn || !mobileMenu) return;

  const setMenu = (open, restoreFocus = false) => {
    mobileMenu.hidden = !open;
    menuBtn.setAttribute("aria-expanded", String(open));
    menuBtn.setAttribute("aria-label", open ? "Close menu" : "Open menu");
    if (!open && restoreFocus) menuBtn.focus();
  };

  menuBtn.addEventListener("click", () => setMenu(mobileMenu.hidden));

  mobileMenu.addEventListener("click", (e) => {
    if (e.target.closest("a")) setMenu(false);
  });

  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && !mobileMenu.hidden) setMenu(false, true);
  });

  document.addEventListener("click", (e) => {
    if (!mobileMenu.hidden && !header.contains(e.target)) setMenu(false);
  });

  const desktopMq = window.matchMedia("(min-width: 721px)");
  desktopMq.addEventListener("change", (e) => {
    if (e.matches && !mobileMenu.hidden) setMenu(false);
  });
})();
