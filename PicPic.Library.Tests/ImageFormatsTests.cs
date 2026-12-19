using System.Linq;
using PicPic.Library;

namespace PicPic.Library.Tests
{
	public class ImageFormatsTests
	{
		[Theory]
		[InlineData(".png")]
		[InlineData(".JPG")]
		[InlineData(".jfif")]
		[InlineData(".dib")]
		[InlineData(".tiff")]
		[InlineData(".cr2")]
		public void IsSupported_KnownExtensions(string ext)
		{
			Assert.True(ImageFormats.IsSupported(ext));
		}

		[Theory]
		[InlineData(".txt")]
		[InlineData("")]
		[InlineData(null)]
		public void IsSupported_UnknownExtensions(string ext)
		{
			Assert.False(ImageFormats.IsSupported(ext));
		}

		[Fact]
		public void Extensions_AreUnique()
		{
			string[] all = ImageFormats.All.SelectMany(f => f.Extensions).ToArray();
			Assert.Equal(all.Length, all.Distinct().Count());
		}

		[Theory]
		[InlineData(".png", true)]
		[InlineData(".jpeg", true)]
		[InlineData(".rle", true)]
		[InlineData(".ico", true)]
		[InlineData(".webp", true)]
		[InlineData(".svg", false)]
		[InlineData(".psd", false)]
		[InlineData(".txt", false)]
		public void CanSave(string ext, bool expected)
		{
			Assert.Equal(expected, ImageFormats.CanSave(ext));
		}

		[Fact]
		public void OpenFilter_ListsEveryExtensionOnce_WithoutTypos()
		{
			string filter = ImageFormats.GetOpenFilter("All images", "All files");
			string[] parts = filter.Split('|');

			Assert.Equal(2 + 2 * ImageFormats.All.Count + 2, parts.Length);
			Assert.StartsWith("All images (*.png, ", parts[0]);
			Assert.DoesNotContain(",", parts[1]);
			Assert.Contains("*.bmp;*.dib", parts[1]);
			Assert.Equal("All files (*.*)", parts[^2]);
			Assert.Equal("*.*", parts[^1]);
		}

		[Fact]
		public void SaveFilter_ListsOnlySavableFormats_WithFullPatterns()
		{
			string[] parts = ImageFormats.GetSaveFilter().Split('|');

			Assert.Equal(14, parts.Length);
			Assert.Equal("JPG (*.jpg, *.jpeg, *.jpe, *.jfif, *.exif)", parts[2]);
			Assert.Equal("*.jpg;*.jpeg;*.jpe;*.jfif;*.exif", parts[3]);
			Assert.DoesNotContain("SVG", ImageFormats.GetSaveFilter());
		}

		[Theory]
		[InlineData(".png", 1)]
		[InlineData(".jpeg", 2)]
		[InlineData(".gif", 3)]
		[InlineData(".dib", 4)]
		[InlineData(".tif", 5)]
		[InlineData(".ico", 6)]
		[InlineData(".webp", 7)]
		[InlineData(".svg", 1)]
		[InlineData(".txt", 1)]
		public void GetSaveFilterIndex_MapsExtensionToFilterEntry(string ext, int expected)
		{
			Assert.Equal(expected, ImageFormats.GetSaveFilterIndex(ext));
		}

		[Fact]
		public void FromSaveFilterIndex_RoundTripsWithGetSaveFilterIndex()
		{
			foreach (string ext in new[] { ".png", ".jpg", ".gif", ".bmp", ".tif", ".ico", ".webp" })
			{
				int index = ImageFormats.GetSaveFilterIndex(ext);
				Assert.Equal(ext, ImageFormats.FromSaveFilterIndex(index).DefaultExtension);
			}
		}

		[Fact]
		public void DefaultExtension_IsOwnedByItsFormat()
		{
			foreach (ImageFormatInfo f in ImageFormats.All)
				Assert.Contains(f.DefaultExtension, f.Extensions);
		}
	}
}
