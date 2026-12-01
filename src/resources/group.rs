/*!
Group Icons and Cursors.

References:

* <http://msdn.microsoft.com/en-us/library/ms997538.aspx>
* <https://devblogs.microsoft.com/oldnewthing/20120720-00/?p=7083>
* <https://github.com/MathewSachin/NIco/wiki/Ico,-Cur-and-PE-Formats>

# Examples

The following example prints all group icon resource names which contain a PNG image.

```
// Acquire the resources of a Portable Executable file
let resources: pelite::resources::ResourceDirectory;

# fn example(resources: pelite::resources::ResourceDirectory<'_>) {
// Iterate over the group icons in the resources and throw away any invalid results
// If the resources contain no group icons the iterator is empty
for (name, group) in resources.icons().filter_map(Result::ok) {
	// Enumerate the entries in the group
	for entry in group.entries() {
		// Fetch the image data for this entry
		match group.image(entry.nId) {
			Ok(image) => {
				// Check if the image data starts with the PNG magic bytes
				if image.starts_with(b"\x89PNG") {
					println!("{}: contains PNG", name);
				}
			},
			Err(err) => {
				println!("{}: Error {}!", name, err)
			},
		}
	}
}
# }
```

 */

use alloc::vec::Vec;
use core::{fmt, mem};

#[cfg(feature = "std")]
use std::io;

use crate::Error;
use crate::util::AlignTo;

use super::{ResourceDirectory, ResourceFindError};

use self::image::*;

//----------------------------------------------------------------

const FILE_DIRECTORY_HEADER_SIZE: usize = 6;
const FILE_DIRECTORY_ENTRY_SIZE: usize = 16;

fn cursor_directory_dimensions(image: &[u8]) -> Result<[u8; 2], Error> {
	// Group entries can describe either the visible height or the combined DIB height.
	let (width, height) = if image.starts_with(b"\x89PNG\r\n\x1a\n") {
		let header = image.get(..33).ok_or(Error::Bounds)?;
		if &header[8..16] != b"\0\0\0\x0dIHDR" {
			return Err(Error::BadMagic);
		}
		let width = u32::from_be_bytes(header[16..20].try_into().unwrap());
		let height = u32::from_be_bytes(header[20..24].try_into().unwrap());
		(width, height)
	}
	else {
		let size = u32::from_le_bytes(image.get(..4).ok_or(Error::Bounds)?.try_into().unwrap());
		let header = image.get(..size as usize).ok_or(Error::Bounds)?;
		let (width, height) = match size {
			12 => {
				let width = u16::from_le_bytes(header[4..6].try_into().unwrap());
				let height = u16::from_le_bytes(header[6..8].try_into().unwrap());
				(u32::from(width), u32::from(height))
			},
			40.. => {
				let width = i32::from_le_bytes(header[4..8].try_into().unwrap());
				let height = i32::from_le_bytes(header[8..12].try_into().unwrap());
				(u32::try_from(width).map_err(|_| Error::Invalid)?, height.unsigned_abs())
			},
			_ => return Err(Error::BadMagic),
		};
		// The DIB height includes both the color bitmap and the AND mask.
		if height % 2 != 0 {
			return Err(Error::Invalid);
		}
		(width, height / 2)
	};
	if !(1..=256).contains(&width) || !(1..=256).contains(&height) {
		return Err(Error::Invalid);
	}
	// A zero byte in the file directory represents 256 pixels.
	Ok([width as u8, height as u8])
}

//----------------------------------------------------------------

/// Icon or cursor resource type.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ResourceGroupType {
	/// Icon image resource.
	Icon,
	/// Cursor image resource.
	Cursor,
}
impl ResourceGroupType {
	/// Returns the resource type ID for an icon or cursor image.
	#[inline]
	pub fn id(self) -> u16 {
		match self {
			ResourceGroupType::Icon => crate::image::RT_ICON,
			ResourceGroupType::Cursor => crate::image::RT_CURSOR,
		}
	}
}
impl<'a> From<ResourceGroupType> for super::ResourceName<'a> {
	fn from(resource_type: ResourceGroupType) -> super::ResourceName<'a> {
		resource_type.id().into()
	}
}

/// Group of icon or cursor images.
#[derive(Copy, Clone)]
pub struct ResourceGroup<'a> {
	resources: ResourceDirectory<'a>,
	image: &'a GRPICONDIR,
	entries: &'a [GRPICONDIRENTRY],
}
impl<'a> ResourceGroup<'a> {
	/// Parses an icon or cursor group resource.
	///
	/// Image data lives in separate resource entries and is accessed through the resources argument.
	///
	/// # Errors
	///
	/// * [Misaligned][Error::Misaligned]: The bytes are not aligned to a two-byte boundary.
	/// * [Bounds][Error::Bounds]: The header or entries are truncated, or the group has trailing data.
	/// * [BadMagic][Error::BadMagic]: The reserved field or group type is invalid.
	pub fn new(resources: ResourceDirectory<'a>, bytes: &'a [u8]) -> Result<ResourceGroup<'a>, Error> {
		if !bytes.as_ptr().aligned_to(2) {
			return Err(Error::Misaligned);
		}
		let view = dataview::DataView::from(bytes);
		let image: &GRPICONDIR = view.try_get(0).ok_or(Error::Bounds)?;
		if image.idReserved != 0 || !(image.idType == 1 || image.idType == 2) {
			return Err(Error::BadMagic);
		}
		let header_size = mem::size_of::<GRPICONDIR>();
		let count = image.idCount as usize;
		let total_size = header_size + count * mem::size_of::<GRPICONDIRENTRY>();
		if bytes.len() != total_size {
			return Err(Error::Bounds);
		}
		let entries = view.slice(header_size, count);
		Ok(ResourceGroup { resources, image, entries })
	}
	/// Returns the group header.
	pub fn header(&self) -> &'a GRPICONDIR {
		self.image
	}
	/// Returns the group entries.
	pub fn entries(&self) -> &'a [GRPICONDIRENTRY] {
		self.entries
	}
	/// Returns the group resource type.
	pub fn ty(&self) -> ResourceGroupType {
		match self.image.idType {
			1 => ResourceGroupType::Icon,
			2 => ResourceGroupType::Cursor,
			_ => unreachable!(), // Checked by constructor
		}
	}
	/// Returns image data for an icon or cursor ID.
	///
	/// # Errors
	///
	/// * [NotFound][ResourceFindError::NotFound]: A requested entry is absent.
	/// * [UnexpectedDataEntry][ResourceFindError::UnexpectedDataEntry]: An expected directory contains data.
	/// * [UnexpectedDirectory][ResourceFindError::UnexpectedDirectory]: An expected data entry is a directory.
	/// * [Pe][ResourceFindError::Pe]: A resource directory, entry, or data range is malformed.
	pub fn image(&self, id: u16) -> Result<&'a [u8], ResourceFindError> {
		self.resources.root()?.get_dir(self.ty().into())?.get_dir(id.into())?.first_data()?.bytes().map_err(ResourceFindError::Pe)
	}
	/// Reassembles the group as an icon (.ico) or cursor (.cur) file.
	///
	/// For cursors, the image header supplies the directory dimensions and the first four bytes of the resource supply the hotspot.
	///
	/// # Errors
	///
	/// * [NotFound][ResourceFindError::NotFound]: A requested entry is absent.
	/// * [UnexpectedDataEntry][ResourceFindError::UnexpectedDataEntry]: An expected directory contains data.
	/// * [UnexpectedDirectory][ResourceFindError::UnexpectedDirectory]: An expected data entry is a directory.
	/// * [Pe][ResourceFindError::Pe]: An image resource is malformed, an output size overflows, or a cursor image lacks hotspot bytes.
	pub fn to_vec(&self) -> Result<Vec<u8>, ResourceFindError> {
		let entries = self.entries();
		let directory_size = entries
			.len()
			.checked_mul(FILE_DIRECTORY_ENTRY_SIZE)
			.and_then(|size| size.checked_add(FILE_DIRECTORY_HEADER_SIZE))
			.ok_or(Error::Overflow)?;
		let mut image_offset = u32::try_from(directory_size).map_err(|_| Error::Overflow)?;
		let mut images = Vec::with_capacity(entries.len());

		for entry in entries {
			let resource = self.image(entry.nId)?;
			let image = match self.ty() {
				ResourceGroupType::Icon => resource,
				ResourceGroupType::Cursor => resource.get(4..).ok_or(Error::Bounds)?,
			};
			image_offset = image_offset.checked_add(u32::try_from(image.len()).map_err(|_| Error::Overflow)?).ok_or(Error::Overflow)?;
			images.push((resource, image));
		}

		let mut bytes = Vec::with_capacity(usize::try_from(image_offset).map_err(|_| Error::Overflow)?);
		bytes.extend_from_slice(dataview::bytes(self.image).get(..FILE_DIRECTORY_HEADER_SIZE).ok_or(Error::Bounds)?);
		let mut image_offset = directory_size as u32;
		for (entry, &(resource, image)) in entries.iter().zip(&images) {
			let entry_bytes = dataview::bytes(entry);
			match self.ty() {
				ResourceGroupType::Icon => bytes.extend_from_slice(&entry_bytes[..8]),
				ResourceGroupType::Cursor => {
					let [width, height] = cursor_directory_dimensions(image)?;
					bytes.extend_from_slice(&[width, height, 0, 0]);
					bytes.extend_from_slice(&resource[..4]);
				},
			}
			let image_size = u32::try_from(image.len()).map_err(|_| Error::Overflow)?;
			bytes.extend_from_slice(&image_size.to_le_bytes());
			bytes.extend_from_slice(&image_offset.to_le_bytes());
			image_offset += image_size;
		}
		for (_, image) in images {
			bytes.extend_from_slice(image);
		}
		Ok(bytes)
	}
	/// Writes the group as an icon or cursor file.
	///
	/// # Errors
	///
	/// * [InvalidData][io::ErrorKind::InvalidData]: A referenced image is missing or malformed, or the file cannot be assembled.
	/// * An I/O error is returned if writing to the destination fails.
	#[cfg(feature = "std")]
	pub fn write(&self, dest: &mut dyn io::Write) -> io::Result<()> {
		let bytes = self.to_vec().map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
		dest.write_all(&bytes)
	}
}

#[rustfmt::skip]
impl fmt::Debug for ResourceGroup<'_> {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		f.debug_struct("ResourceGroup")
			.field("type", &self.ty())
			.field("entries.len", &self.entries().len())
			.finish()
	}
}

#[cfg(all(feature = "std", feature = "serde"))]
impl serde::Serialize for ResourceGroup<'_> {
	fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
		let bytes = self.to_vec().map_err(serde::ser::Error::custom)?;
		#[cfg(feature = "basenc")]
		if serializer.is_human_readable() {
			return serializer.serialize_str(&basenc::Base64Std.encode(&bytes));
		}
		serializer.serialize_bytes(&bytes)
	}
}

/// Group Icon.
pub type GroupIcon<'a> = ResourceGroup<'a>;
/// Group Cursor.
pub type GroupCursor<'a> = ResourceGroup<'a>;

//----------------------------------------------------------------

#[cfg(test)]
mod tests {
	use super::{FILE_DIRECTORY_ENTRY_SIZE, FILE_DIRECTORY_HEADER_SIZE};
	use crate::pe32::PeFile;

	#[test]
	fn find_and_serialize_icon_by_name() {
		#[repr(align(8))]
		struct Aligned<T>(T);
		let image = Aligned(*include_bytes!("../../demo/Demo.dll"));
		let file = PeFile::from_bytes(&image.0).unwrap();
		let resources = file.resources().unwrap();
		let (name, group) = resources.icons().next().unwrap().unwrap();
		let icon = resources.find_icon(name).unwrap().to_vec().unwrap();

		assert_eq!(icon, group.to_vec().unwrap());
		assert_eq!(icon, resources.default_icon().unwrap().to_vec().unwrap());
		assert_eq!(&icon[..4], &[0, 0, 1, 0]);
		assert_eq!(u16::from_le_bytes([icon[4], icon[5]]) as usize, group.entries().len());
		assert_eq!(
			u32::from_le_bytes(icon[18..22].try_into().unwrap()) as usize,
			FILE_DIRECTORY_HEADER_SIZE + group.entries().len() * FILE_DIRECTORY_ENTRY_SIZE,
		);

		#[cfg(all(feature = "std", feature = "serde"))]
		{
			use crate::image::{IMAGE_DATA_DIRECTORY, IMAGE_RESOURCE_DIRECTORY};
			use crate::resources::{ResourceDirectory, ResourceName};
			use super::ResourceGroup;

			let root: IMAGE_RESOURCE_DIRECTORY = dataview::zeroed();
			let data_directory: IMAGE_DATA_DIRECTORY = dataview::zeroed();
			let empty_resources = ResourceDirectory::new(dataview::bytes(&root), &data_directory);
			let group_bytes = resources.find_resource(&[ResourceName::GROUP_ICON, name]).unwrap();
			let missing_image = ResourceGroup::new(empty_resources, group_bytes).unwrap();
			assert_eq!(serde_json::to_value(missing_image).unwrap_err().to_string(), "entry not found");
		}
	}
}

//----------------------------------------------------------------

#[allow(non_snake_case)]
pub mod image {
	use crate::Pod;
	#[derive(Copy, Clone, Debug)]
	#[repr(C)]
	pub struct GRPICONDIR {
		pub idReserved: u16,
		pub idType: u16,
		pub idCount: u16,
		pub idEntries: [GRPICONDIRENTRY; 0],
	}
	#[derive(Copy, Clone, Debug)]
	#[repr(C)]
	pub struct GRPICONDIRENTRY {
		pub bWidth: u8,
		pub bHeight: u8,
		pub bColorCount: u8,
		pub bReserved: u8,
		pub wPlanes: u16,
		pub wBitCount: u16,
		pub dwBytesInResLo: u16,
		pub dwBytesInResHi: u16,
		pub nId: u16,
	}
	impl GRPICONDIRENTRY {
		pub fn bytes_in_resource(&self) -> u32 {
			self.dwBytesInResHi as u32 * 0x10000 + self.dwBytesInResLo as u32
		}
	}
	unsafe impl Pod for GRPICONDIR {}
	unsafe impl Pod for GRPICONDIRENTRY {}
}
