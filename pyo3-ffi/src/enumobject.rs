use crate::object::PyTypeObject;

extern_libpython! {
    #[cfg_attr(all(Py_3_16, Py_LIMITED_API), deprecated)]
    pub static mut PyEnum_Type: PyTypeObject;
    #[cfg_attr(all(Py_3_16, Py_LIMITED_API), deprecated)]
    pub static mut PyReversed_Type: PyTypeObject;
}
