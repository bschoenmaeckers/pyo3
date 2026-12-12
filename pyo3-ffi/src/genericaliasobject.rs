use crate::PyObject;
#[cfg(not(RustPython))]
use crate::PyTypeObject;

extern_libpython! {
    #[cfg_attr(all(PyPy, not(Py_3_12)), link_name = "PyPy_GenericAlias")]
    pub fn Py_GenericAlias(origin: *mut PyObject, args: *mut PyObject) -> *mut PyObject;

    #[cfg(not(RustPython))]
    #[cfg_attr(all(PyPy, not(Py_3_12)), link_name = "PyPy_GenericAliasType")]
    #[cfg_attr(all(Py_3_16, Py_LIMITED_API), deprecated)]
    pub static mut Py_GenericAliasType: PyTypeObject;
}
