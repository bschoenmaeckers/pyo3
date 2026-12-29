#[cfg(all(Py_LIMITED_API, Py_3_16))]
use crate::Py_CONSTANT_Range_Type;
use crate::object::*;
use core::ffi::c_int;

extern_libpython! {
    #[cfg(not(RustPython))]
    #[cfg_attr(
        all(Py_3_16, Py_LIMITED_API),
        deprecated(note = "Direct access to static type objects is deprecated in the Python 3.16 Limited API")
    )]
    pub static mut PyRange_Type: PyTypeObject;
    #[cfg(not(RustPython))]
    #[cfg_attr(
        all(Py_3_16, Py_LIMITED_API),
        deprecated(note = "Direct access to static type objects is deprecated in the Python 3.16 Limited API")
    )]
    pub static mut PyRangeIter_Type: PyTypeObject;
    #[cfg(not(RustPython))]
    #[cfg_attr(
        all(Py_3_16, Py_LIMITED_API),
        deprecated(note = "Direct access to static type objects is deprecated in the Python 3.16 Limited API")
    )]
    pub static mut PyLongRangeIter_Type: PyTypeObject;

    #[cfg(RustPython)]
    pub fn PyRange_Check(op: *mut PyObject) -> c_int;
}

#[inline]
#[cfg(not(RustPython))]
pub unsafe fn PyRange_Check(op: *mut PyObject) -> c_int {
    #[cfg(all(Py_LIMITED_API, Py_3_16))]
    let ty = Py_GetConstantBorrowed(Py_CONSTANT_Range_Type).cast();
    #[cfg(not(all(Py_LIMITED_API, Py_3_16)))]
    let ty = &raw mut PyRange_Type;
    Py_IS_TYPE(op, ty)
}
