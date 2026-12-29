#[cfg(all(Py_LIMITED_API, Py_3_16))]
use crate::Py_CONSTANT_ByteArray_Type;
use crate::object::*;
use crate::pyport::Py_ssize_t;
use core::ffi::{c_char, c_int};

#[cfg(not(RustPython))]
extern_libpython! {
    #[cfg_attr(
        all(Py_3_16, Py_LIMITED_API),
        deprecated(note = "Direct access to static type objects is deprecated in the Python 3.16 Limited API")
    )]
    pub static mut PyByteArray_Type: PyTypeObject;

    #[cfg_attr(
        all(Py_3_16, Py_LIMITED_API),
        deprecated(note = "Direct access to static type objects is deprecated in the Python 3.16 Limited API")
    )]
    pub static mut PyByteArrayIter_Type: PyTypeObject;
}

#[inline]
#[cfg(not(RustPython))]
pub unsafe fn PyByteArray_Check(op: *mut PyObject) -> c_int {
    #[cfg(all(Py_LIMITED_API, Py_3_16))]
    let ty = Py_GetConstantBorrowed(Py_CONSTANT_ByteArray_Type).cast();
    #[cfg(not(all(Py_LIMITED_API, Py_3_16)))]
    let ty = &raw mut PyByteArray_Type;
    PyObject_TypeCheck(op, ty)
}

#[inline]
#[cfg(not(RustPython))]
pub unsafe fn PyByteArray_CheckExact(op: *mut PyObject) -> c_int {
    #[cfg(all(Py_LIMITED_API, Py_3_16))]
    let ty = Py_GetConstantBorrowed(Py_CONSTANT_ByteArray_Type).cast();
    #[cfg(not(all(Py_LIMITED_API, Py_3_16)))]
    let ty = &raw mut PyByteArray_Type;
    Py_IS_TYPE(op, ty)
}

extern_libpython! {
    #[cfg(RustPython)]
    pub fn PyByteArray_Check(op: *mut PyObject) -> c_int;
    #[cfg(RustPython)]
    pub fn PyByteArray_CheckExact(op: *mut PyObject) -> c_int;

    pub fn PyByteArray_FromObject(o: *mut PyObject) -> *mut PyObject;
    pub fn PyByteArray_Concat(a: *mut PyObject, b: *mut PyObject) -> *mut PyObject;
    pub fn PyByteArray_FromStringAndSize(string: *const c_char, len: Py_ssize_t) -> *mut PyObject;
    pub fn PyByteArray_Size(bytearray: *mut PyObject) -> Py_ssize_t;
    pub fn PyByteArray_AsString(bytearray: *mut PyObject) -> *mut c_char;
    pub fn PyByteArray_Resize(bytearray: *mut PyObject, len: Py_ssize_t) -> c_int;
}
