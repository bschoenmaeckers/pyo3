use crate::object::*;
use crate::pyport::Py_ssize_t;
#[cfg(all(Py_LIMITED_API, Py_3_16))]
use crate::{Py_CONSTANT_FrozenSet_Type, Py_CONSTANT_Set_Type};
use core::ffi::c_int;

#[cfg(not(RustPython))]
extern_libpython! {
    #[cfg_attr(
        all(Py_3_16, Py_LIMITED_API),
        deprecated(note = "Direct access to static type objects is deprecated in the Python 3.16 Limited API")
    )]
    pub static mut PySet_Type: PyTypeObject;
    #[cfg_attr(
        all(Py_3_16, Py_LIMITED_API),
        deprecated(note = "Direct access to static type objects is deprecated in the Python 3.16 Limited API")
    )]
    pub static mut PyFrozenSet_Type: PyTypeObject;
    #[cfg_attr(
        all(Py_3_16, Py_LIMITED_API),
        deprecated(note = "Direct access to static type objects is deprecated in the Python 3.16 Limited API")
    )]
    pub static mut PySetIter_Type: PyTypeObject;
}

extern_libpython! {
    pub fn PySet_New(arg1: *mut PyObject) -> *mut PyObject;
    pub fn PyFrozenSet_New(arg1: *mut PyObject) -> *mut PyObject;

    pub fn PySet_Add(set: *mut PyObject, key: *mut PyObject) -> c_int;
    pub fn PySet_Clear(set: *mut PyObject) -> c_int;
    pub fn PySet_Contains(anyset: *mut PyObject, key: *mut PyObject) -> c_int;
    pub fn PySet_Discard(set: *mut PyObject, key: *mut PyObject) -> c_int;
    pub fn PySet_Pop(set: *mut PyObject) -> *mut PyObject;
    pub fn PySet_Size(anyset: *mut PyObject) -> Py_ssize_t;

    #[cfg(RustPython)]
    pub fn PyFrozenSet_CheckExact(ob: *mut PyObject) -> c_int;

    #[cfg(RustPython)]
    pub fn PyFrozenSet_Check(ob: *mut PyObject) -> c_int;

    #[cfg(RustPython)]
    pub fn PyAnySet_CheckExact(ob: *mut PyObject) -> c_int;

    #[cfg(RustPython)]
    pub fn PyAnySet_Check(ob: *mut PyObject) -> c_int;

    #[cfg(RustPython)]
    pub fn PySet_CheckExact(op: *mut PyObject) -> c_int;

    #[cfg(RustPython)]
    pub fn PySet_Check(ob: *mut PyObject) -> c_int;
}

#[inline]
#[cfg(not(any(GraalPy, RustPython)))]
pub unsafe fn PyFrozenSet_CheckExact(ob: *mut PyObject) -> c_int {
    #[cfg(all(Py_LIMITED_API, Py_3_16))]
    let frozen_set_type = Py_GetConstantBorrowed(Py_CONSTANT_FrozenSet_Type).cast();
    #[cfg(not(all(Py_LIMITED_API, Py_3_16)))]
    let frozen_set_type = &raw mut PyFrozenSet_Type;
    (Py_TYPE(ob) == frozen_set_type) as c_int
}

#[inline]
#[cfg(not(RustPython))]
pub unsafe fn PyFrozenSet_Check(ob: *mut PyObject) -> c_int {
    #[cfg(all(Py_LIMITED_API, Py_3_16))]
    let frozen_set_type = Py_GetConstantBorrowed(Py_CONSTANT_FrozenSet_Type).cast();
    #[cfg(not(all(Py_LIMITED_API, Py_3_16)))]
    let frozen_set_type = &raw mut PyFrozenSet_Type;
    (Py_TYPE(ob) == frozen_set_type || PyType_IsSubtype(Py_TYPE(ob), frozen_set_type) != 0) as c_int
}

#[inline]
#[cfg(not(RustPython))]
pub unsafe fn PyAnySet_CheckExact(ob: *mut PyObject) -> c_int {
    #[cfg(all(Py_LIMITED_API, Py_3_16))]
    let set_type = Py_GetConstantBorrowed(Py_CONSTANT_Set_Type).cast();
    #[cfg(not(all(Py_LIMITED_API, Py_3_16)))]
    let set_type = &raw mut PySet_Type;
    #[cfg(all(Py_LIMITED_API, Py_3_16))]
    let frozen_set_type = Py_GetConstantBorrowed(Py_CONSTANT_FrozenSet_Type).cast();
    #[cfg(not(all(Py_LIMITED_API, Py_3_16)))]
    let frozen_set_type = &raw mut PyFrozenSet_Type;
    (Py_TYPE(ob) == set_type || Py_TYPE(ob) == frozen_set_type) as c_int
}

#[inline]
#[cfg(not(RustPython))]
pub unsafe fn PyAnySet_Check(ob: *mut PyObject) -> c_int {
    #[cfg(all(Py_LIMITED_API, Py_3_16))]
    let set_type = Py_GetConstantBorrowed(Py_CONSTANT_Set_Type).cast();
    #[cfg(not(all(Py_LIMITED_API, Py_3_16)))]
    let set_type = &raw mut PySet_Type;
    #[cfg(all(Py_LIMITED_API, Py_3_16))]
    let frozen_set_type = Py_GetConstantBorrowed(Py_CONSTANT_FrozenSet_Type).cast();
    #[cfg(not(all(Py_LIMITED_API, Py_3_16)))]
    let frozen_set_type = &raw mut PyFrozenSet_Type;
    (PyAnySet_CheckExact(ob) != 0
        || PyType_IsSubtype(Py_TYPE(ob), set_type) != 0
        || PyType_IsSubtype(Py_TYPE(ob), frozen_set_type) != 0) as c_int
}

#[inline]
#[cfg(all(Py_3_10, not(RustPython)))]
pub unsafe fn PySet_CheckExact(op: *mut PyObject) -> c_int {
    #[cfg(all(Py_LIMITED_API, Py_3_16))]
    let set_type = Py_GetConstantBorrowed(Py_CONSTANT_Set_Type).cast();
    #[cfg(not(all(Py_LIMITED_API, Py_3_16)))]
    let set_type = &raw mut PySet_Type;
    crate::Py_IS_TYPE(op, set_type)
}

#[inline]
#[cfg(not(RustPython))]
pub unsafe fn PySet_Check(ob: *mut PyObject) -> c_int {
    #[cfg(all(Py_LIMITED_API, Py_3_16))]
    let set_type = Py_GetConstantBorrowed(Py_CONSTANT_Set_Type).cast();
    #[cfg(not(all(Py_LIMITED_API, Py_3_16)))]
    let set_type = &raw mut PySet_Type;
    (Py_TYPE(ob) == set_type || PyType_IsSubtype(Py_TYPE(ob), set_type) != 0) as c_int
}
