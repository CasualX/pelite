use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};
use std::path::Path;
use std::{io, ptr};

use windows_sys::Win32::Foundation::{GENERIC_READ, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{CreateFileW, GetFileSizeEx, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, OPEN_EXISTING};
use windows_sys::Win32::System::Memory::{CreateFileMappingW, FILE_MAP_COPY, FILE_MAP_READ, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile, PAGE_READONLY, SEC_IMAGE, UnmapViewOfFile};

fn open_backing_file(path: &Path) -> io::Result<OwnedHandle> {
	let mut wpath: Vec<u16> = path.as_os_str().encode_wide().collect();
	wpath.push(0);
	let file = unsafe { CreateFileW(wpath.as_ptr(), GENERIC_READ, FILE_SHARE_READ, ptr::null(), OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, ptr::null_mut()) };
	if file == INVALID_HANDLE_VALUE {
		return Err(io::Error::last_os_error());
	}
	Ok(unsafe { OwnedHandle::from_raw_handle(file) })
}

//----------------------------------------------------------------

/// Memory mapped image.
pub struct ImageMap {
	handle: OwnedHandle,
	_file: OwnedHandle,
	bytes: *mut [u8],
}
impl ImageMap {
	/// Maps the executable image into memory with correctly aligned sections.
	///
	/// Windows denies write access to the backing file until the mapping is dropped.
	#[inline]
	pub fn open<P: AsRef<Path> + ?Sized>(path: &P) -> io::Result<ImageMap> {
		unsafe { Self::_open(path.as_ref()) }
	}
	unsafe fn _open(path: &Path) -> io::Result<ImageMap> { unsafe {
		let file = open_backing_file(path)?;
		let map = CreateFileMappingW(file.as_raw_handle(), ptr::null(), PAGE_READONLY | SEC_IMAGE, 0, 0, ptr::null());
		if map.is_null() {
			return Err(io::Error::last_os_error());
		}
		let handle = OwnedHandle::from_raw_handle(map);
		let view = MapViewOfFile(handle.as_raw_handle(), FILE_MAP_COPY, 0, 0, 0);
		if view.Value.is_null() {
			return Err(io::Error::last_os_error());
		}
		// SEC_IMAGE maps the headers. SizeOfImage has the same offset for PE32 and PE32+.
		use crate::image::{IMAGE_DOS_HEADER, IMAGE_NT_HEADERS64};
		let dos_header: *const IMAGE_DOS_HEADER = view.Value.cast();
		let nt_header: *const IMAGE_NT_HEADERS64 = view.Value.add((*dos_header).e_lfanew as usize).cast();
		let size_of = (*nt_header).OptionalHeader.SizeOfImage;
		let bytes = ptr::slice_from_raw_parts_mut(view.Value.cast(), size_of as usize);
		Ok(ImageMap { handle, _file: file, bytes })
	}}
}
impl AsRawHandle for ImageMap {
	#[inline]
	fn as_raw_handle(&self) -> RawHandle {
		self.handle.as_raw_handle()
	}
}
impl AsRef<[u8]> for ImageMap {
	#[inline]
	fn as_ref(&self) -> &[u8] {
		unsafe { &*self.bytes }
	}
}
impl Drop for ImageMap {
	#[inline]
	fn drop(&mut self) {
		unsafe { UnmapViewOfFile(MEMORY_MAPPED_VIEW_ADDRESS { Value: self.bytes.cast() }); }
	}
}

//----------------------------------------------------------------

/// Memory mapped file.
pub struct FileMap {
	handle: OwnedHandle,
	_file: OwnedHandle,
	bytes: *mut [u8],
}
impl FileMap {
	/// Maps the whole file into memory.
	///
	/// Windows denies write access to the backing file until the mapping is dropped.
	#[inline]
	pub fn open<P: AsRef<Path> + ?Sized>(path: &P) -> io::Result<FileMap> {
		unsafe { Self::_open(path.as_ref()) }
	}
	unsafe fn _open(path: &Path) -> io::Result<FileMap> { unsafe {
		let file = open_backing_file(path)?;
		let mut file_size = 0i64;
		if GetFileSizeEx(file.as_raw_handle(), &mut file_size) == 0 {
			return Err(io::Error::last_os_error());
		}
		let size = usize::try_from(file_size)
			.map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "file is too large to map"))?;
		// Create the memory file mapping
		let map = CreateFileMappingW(file.as_raw_handle(), ptr::null(), PAGE_READONLY, 0, 0, ptr::null());
		if map.is_null() {
			return Err(io::Error::last_os_error());
		};
		let handle = OwnedHandle::from_raw_handle(map);
		// Map view of the file
		let view = MapViewOfFile(handle.as_raw_handle(), FILE_MAP_READ, 0, 0, 0);
		if view.Value.is_null() {
			return Err(io::Error::last_os_error());
		}
		let bytes = ptr::slice_from_raw_parts_mut(view.Value.cast(), size);
		Ok(FileMap { handle, _file: file, bytes })
	}}
}
impl AsRawHandle for FileMap {
	#[inline]
	fn as_raw_handle(&self) -> RawHandle {
		self.handle.as_raw_handle()
	}
}
impl AsRef<[u8]> for FileMap {
	#[inline]
	fn as_ref(&self) -> &[u8] {
		unsafe { &*self.bytes }
	}
}
impl Drop for FileMap {
	#[inline]
	fn drop(&mut self) {
		unsafe { UnmapViewOfFile(MEMORY_MAPPED_VIEW_ADDRESS { Value: self.bytes.cast() }); }
	}
}
