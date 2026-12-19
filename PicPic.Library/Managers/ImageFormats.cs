using System;
using System.Collections.Generic;
using System.Linq;

namespace PicPic.Library
{
	public sealed class ImageFormatInfo
	{
		public string Name { get; }
		public string DefaultExtension { get; }
		public bool CanSave { get; }
		public IReadOnlyList<string> Extensions { get; }

		internal ImageFormatInfo(string name, string defaultExtension, bool canSave, params string[] extensions)
		{
			Name = name;
			DefaultExtension = defaultExtension;
			CanSave = canSave;
			Extensions = extensions;
		}

		public string Description => Name + " (" + string.Join(", ", Extensions.Select(e => "*" + e)) + ")";
		public string Pattern => string.Join(";", Extensions.Select(e => "*" + e));
	}

	/// <summary>
	/// Single owner of the supported image extensions and everything derived from them: dialog filters,
	/// save eligibility and the save-dialog filter index mapping.
	/// </summary>
	public static class ImageFormats
	{
		public static readonly IReadOnlyList<ImageFormatInfo> All = new[]
		{
			new ImageFormatInfo("PNG", ".png", true, ".png"),
			new ImageFormatInfo("JPG", ".jpg", true, ".jpg", ".jpeg", ".jpe", ".jfif", ".exif"),
			new ImageFormatInfo("GIF", ".gif", true, ".gif"),
			new ImageFormatInfo("BMP", ".bmp", true, ".bmp", ".dib", ".rle"),
			new ImageFormatInfo("TIF", ".tif", true, ".tiff", ".tif"),
			new ImageFormatInfo("ICO", ".ico", true, ".ico"),
			new ImageFormatInfo("WEBP", ".webp", true, ".webp"),
			new ImageFormatInfo("SVG", ".svg", false, ".svg"),
			new ImageFormatInfo("DirectDraw Surface", ".dds", false, ".dds"),
			new ImageFormatInfo("Targa", ".tga", false, ".tga"),
			new ImageFormatInfo("Photoshop Document", ".psd", false, ".psd"),
			new ImageFormatInfo("Canon Digital Camera Raw", ".cr2", false, ".cr2"),
		};

		private static readonly ImageFormatInfo[] Savable = All.Where(f => f.CanSave).ToArray();

		public static ImageFormatInfo FromExtension(string extension)
		{
			if (string.IsNullOrEmpty(extension)) return null;
			return All.FirstOrDefault(f => f.Extensions.Contains(extension, StringComparer.OrdinalIgnoreCase));
		}

		public static bool IsSupported(string extension)
		{
			return FromExtension(extension) != null;
		}

		public static bool CanSave(string extension)
		{
			ImageFormatInfo format = FromExtension(extension);
			return format != null && format.CanSave;
		}

		public static string GetOpenFilter(string allFormatsLabel, string allFilesLabel)
		{
			string[] extensions = All.SelectMany(f => f.Extensions).ToArray();
			string allFormats = allFormatsLabel + " (" + string.Join(", ", extensions.Select(e => "*" + e)) + ")|" + string.Join(";", extensions.Select(e => "*" + e));
			string perFormat = string.Join("|", All.Select(f => f.Description + "|" + f.Pattern));
			return allFormats + "|" + perFormat + "|" + allFilesLabel + " (*.*)|*.*";
		}

		public static string GetSaveFilter()
		{
			return string.Join("|", Savable.Select(f => f.Description + "|" + f.Pattern));
		}

		/// <summary>1-based index into <see cref="GetSaveFilter"/>; the first entry when the extension cannot be saved.</summary>
		public static int GetSaveFilterIndex(string extension)
		{
			ImageFormatInfo format = FromExtension(extension);
			int index = format == null ? -1 : Array.IndexOf(Savable, format);
			return index + 1 > 0 ? index + 1 : 1;
		}

		public static ImageFormatInfo FromSaveFilterIndex(int filterIndex)
		{
			return Savable[filterIndex - 1];
		}
	}
}
