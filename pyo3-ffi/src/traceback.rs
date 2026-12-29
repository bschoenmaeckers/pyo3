#[cfg(all(Py_LIMITED_API, Py_3_16))]
use crate::Py_CONSTANT_TraceBack_Type;
use crate::object::*;
use core::ffi::c_int;

extern_libpython! {
    pub fn PyTraceBack_Here(arg1: *mut crate::PyFrameObject) -> c_int;
    pub fn PyTraceBack_Print(arg1: *mut PyObject, arg2: *mut PyObject) -> c_int;

    #[cfg(not(RustPython))]
    #[cfg_attr(
        all(Py_3_16, Py_LIMITED_API),
        deprecated(note = "Direct access to static type objects is deprecated in the Python 3.16 Limited API")
    )]
    pub static mut PyTraceBack_Type: PyTypeObject;

    #[cfg(RustPython)]
    pub fn PyTraceBack_Check(op: *mut PyObject) -> c_int;
}

#[inline]
#[cfg(not(RustPython))]
pub unsafe fn PyTraceBack_Check(op: *mut PyObject) -> c_int {
    #[cfg(all(Py_LIMITED_API, Py_3_16))]
    let ty = Py_GetConstantBorrowed(Py_CONSTANT_TraceBack_Type).cast();
    #[cfg(not(all(Py_LIMITED_API, Py_3_16)))]
    let ty = &raw mut PyTraceBack_Type;
    Py_IS_TYPE(op, ty)
}
