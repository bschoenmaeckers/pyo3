#[cfg(all(Py_LIMITED_API, Py_3_16))]
use crate::Py_CONSTANT_ByteArray_Type;
use crate::object::*;
use crate::pyport::Py_ssize_t;
use core::ffi::{c_char, c_int};

#[cfg(not(RustPython))]
extern_libpython! {
    #[cfg_attr(all(PyPy, not(Py_3_12)), link_name = "PyPyByteArray_Type")]
    #[cfg_attr(all(Py_3_16, Py_LIMITED_API), deprecated)]
    pub static mut PyByteArray_Type: PyTypeObject;

    #[cfg_attr(all(Py_3_16, Py_LIMITED_API), deprecated)]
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

    #[cfg_attr(all(PyPy, not(Py_3_12)), link_name = "PyPyByteArray_FromObject")]
    pub fn PyByteArray_FromObject(o: *mut PyObject) -> *mut PyObject;
    #[cfg_attr(all(PyPy, not(Py_3_12)), link_name = "PyPyByteArray_Concat")]
    pub fn PyByteArray_Concat(a: *mut PyObject, b: *mut PyObject) -> *mut PyObject;
    #[cfg_attr(all(PyPy, not(Py_3_12)), link_name = "PyPyByteArray_FromStringAndSize")]
    pub fn PyByteArray_FromStringAndSize(string: *const c_char, len: Py_ssize_t) -> *mut PyObject;
    #[cfg_attr(all(PyPy, not(Py_3_12)), link_name = "PyPyByteArray_Size")]
    pub fn PyByteArray_Size(bytearray: *mut PyObject) -> Py_ssize_t;
    #[cfg_attr(all(PyPy, not(Py_3_12)), link_name = "PyPyByteArray_AsString")]
    pub fn PyByteArray_AsString(bytearray: *mut PyObject) -> *mut c_char;
    #[cfg_attr(all(PyPy, not(Py_3_12)), link_name = "PyPyByteArray_Resize")]
    pub fn PyByteArray_Resize(bytearray: *mut PyObject, len: Py_ssize_t) -> c_int;
}
