#[cfg(all(Py_LIMITED_API, Py_3_16))]
use crate::Py_CONSTANT_Complex_Type;
use crate::object::*;
use core::ffi::{c_double, c_int};

#[cfg(not(RustPython))]
extern_libpython! {
    #[cfg_attr(
        all(Py_3_16, Py_LIMITED_API),
        deprecated(note = "Direct access to static type objects is deprecated in the Python 3.16 Limited API")
    )]
    pub static mut PyComplex_Type: PyTypeObject;
}

#[inline]
#[cfg(not(RustPython))]
pub unsafe fn PyComplex_Check(op: *mut PyObject) -> c_int {
    #[cfg(all(Py_LIMITED_API, Py_3_16))]
    let ty = Py_GetConstantBorrowed(Py_CONSTANT_Complex_Type).cast();
    #[cfg(not(all(Py_LIMITED_API, Py_3_16)))]
    let ty = &raw mut PyComplex_Type;
    PyObject_TypeCheck(op, ty)
}

#[inline]
#[cfg(not(RustPython))]
pub unsafe fn PyComplex_CheckExact(op: *mut PyObject) -> c_int {
    #[cfg(all(Py_LIMITED_API, Py_3_16))]
    let ty = Py_GetConstantBorrowed(Py_CONSTANT_Complex_Type).cast();
    #[cfg(not(all(Py_LIMITED_API, Py_3_16)))]
    let ty = &raw mut PyComplex_Type;
    Py_IS_TYPE(op, ty)
}

extern_libpython! {
    #[cfg(RustPython)]
    pub fn PyComplex_Check(op: *mut PyObject) -> c_int;
    #[cfg(RustPython)]
    pub fn PyComplex_CheckExact(op: *mut PyObject) -> c_int;

    // skipped non-limited PyComplex_FromCComplex
    pub fn PyComplex_FromDoubles(real: c_double, imag: c_double) -> *mut PyObject;

    pub fn PyComplex_RealAsDouble(op: *mut PyObject) -> c_double;
    pub fn PyComplex_ImagAsDouble(op: *mut PyObject) -> c_double;
}
