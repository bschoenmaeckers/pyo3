use crate::object::*;
#[cfg(not(all(Py_3_16, Py_LIMITED_API)))]
use core::ffi::c_int;

#[cfg(not(RustPython))]
extern_libpython! {
    #[cfg_attr(
        all(Py_3_16, Py_LIMITED_API),
        deprecated(note = "Direct access to static type objects is deprecated in the Python 3.16 Limited API")
    )]
    pub static mut PySeqIter_Type: PyTypeObject;
    #[cfg_attr(
        all(Py_3_16, Py_LIMITED_API),
        deprecated(note = "Direct access to static type objects is deprecated in the Python 3.16 Limited API")
    )]
    pub static mut PyCallIter_Type: PyTypeObject;
}

#[inline]
#[cfg(not(RustPython))]
#[cfg(not(all(Py_3_16, Py_LIMITED_API)))]
pub unsafe fn PySeqIter_Check(op: *mut PyObject) -> c_int {
    Py_IS_TYPE(op, &raw mut PySeqIter_Type)
}

extern_libpython! {
    #[cfg(RustPython)]
    pub fn PySeqIter_Check(op: *mut PyObject) -> c_int;

    pub fn PySeqIter_New(arg1: *mut PyObject) -> *mut PyObject;
}

#[inline]
#[cfg(not(RustPython))]
#[cfg(not(all(Py_3_16, Py_LIMITED_API)))]
pub unsafe fn PyCallIter_Check(op: *mut PyObject) -> c_int {
    Py_IS_TYPE(op, &raw mut PyCallIter_Type)
}

extern_libpython! {
    #[cfg(RustPython)]
    pub fn PyCallIter_Check(op: *mut PyObject) -> c_int;

    pub fn PyCallIter_New(arg1: *mut PyObject, arg2: *mut PyObject) -> *mut PyObject;
}
