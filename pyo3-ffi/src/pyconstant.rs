use core::ffi::c_uint;

#[cfg(Py_3_13)]
pub const Py_CONSTANT_NONE: c_uint = 0;
#[cfg(Py_3_13)]
pub const Py_CONSTANT_FALSE: c_uint = 1;
#[cfg(Py_3_13)]
pub const Py_CONSTANT_TRUE: c_uint = 2;
#[cfg(Py_3_13)]
pub const Py_CONSTANT_ELLIPSIS: c_uint = 3;
#[cfg(Py_3_13)]
pub const Py_CONSTANT_NOT_IMPLEMENTED: c_uint = 4;
#[cfg(Py_3_13)]
pub const Py_CONSTANT_ZERO: c_uint = 5;
#[cfg(Py_3_13)]
pub const Py_CONSTANT_ONE: c_uint = 6;
#[cfg(Py_3_13)]
pub const Py_CONSTANT_EMPTY_STR: c_uint = 7;
#[cfg(Py_3_13)]
pub const Py_CONSTANT_EMPTY_BYTES: c_uint = 8;
#[cfg(Py_3_13)]
pub const Py_CONSTANT_EMPTY_TUPLE: c_uint = 9;

#[cfg(Py_3_16)]
pub const Py_CONSTANT_BaseObject_Type: c_uint = 76;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Bool_Type: c_uint = 77;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_ByteArray_Type: c_uint = 78;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Bytes_Type: c_uint = 79;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_CFunction_Type: c_uint = 80;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Capsule_Type: c_uint = 81;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_ClassMethodDescr_Type: c_uint = 82;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Complex_Type: c_uint = 83;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_DictProxy_Type: c_uint = 84;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Dict_Type: c_uint = 85;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Ellipsis_Type: c_uint = 86;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Enum_Type: c_uint = 87;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Filter_Type: c_uint = 88;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Float_Type: c_uint = 89;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_FrozenSet_Type: c_uint = 90;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_GetSetDescr_Type: c_uint = 91;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_List_Type: c_uint = 92;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Long_Type: c_uint = 93;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Map_Type: c_uint = 94;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_MemberDescr_Type: c_uint = 95;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_MemoryView_Type: c_uint = 96;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_MethodDescr_Type: c_uint = 97;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Module_Type: c_uint = 98;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Property_Type: c_uint = 99;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Range_Type: c_uint = 100;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Reversed_Type: c_uint = 101;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Set_Type: c_uint = 102;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Slice_Type: c_uint = 103;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Super_Type: c_uint = 104;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_TraceBack_Type: c_uint = 105;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Tuple_Type: c_uint = 106;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Type_Type: c_uint = 107;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Unicode_Type: c_uint = 108;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_WrapperDescr_Type: c_uint = 109;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Zip_Type: c_uint = 110;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_GenericAlias_Type: c_uint = 111;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_Method_Type: c_uint = 112;
#[cfg(Py_3_16)]
pub const Py_CONSTANT_FrozenDict_Type: c_uint = 113;
