use crate::object::PyTypeObject;

extern_libpython! {
    #[cfg_attr(
        all(Py_3_16, Py_LIMITED_API),
        deprecated(note = "Direct access to static type objects is deprecated in the Python 3.16 Limited API")
    )]
    pub static mut PyFilter_Type: PyTypeObject;
    #[cfg_attr(
        all(Py_3_16, Py_LIMITED_API),
        deprecated(note = "Direct access to static type objects is deprecated in the Python 3.16 Limited API")
    )]
    pub static mut PyMap_Type: PyTypeObject;
    #[cfg_attr(
        all(Py_3_16, Py_LIMITED_API),
        deprecated(note = "Direct access to static type objects is deprecated in the Python 3.16 Limited API")
    )]
    pub static mut PyZip_Type: PyTypeObject;
}
