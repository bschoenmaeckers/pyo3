use crate::object::PyTypeObject;

extern_libpython! {
    #[cfg_attr(all(Py_3_16, Py_LIMITED_API), deprecated)]
    pub static mut PyFilter_Type: PyTypeObject;
    #[cfg_attr(all(Py_3_16, Py_LIMITED_API), deprecated)]
    pub static mut PyMap_Type: PyTypeObject;
    #[cfg_attr(all(Py_3_16, Py_LIMITED_API), deprecated)]
    pub static mut PyZip_Type: PyTypeObject;
}
