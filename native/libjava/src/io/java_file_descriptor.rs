use sumatra_vm::{
    data_types::{object::ObjRef, value::Value},
    result::{Error, Result},
    vm::VM, vm_error, AsTypeStr,
};

use libc::{fcntl, F_GETFL, O_APPEND};

#[no_mangle]
pub(crate) fn JAVA_IO_FILEDESCRIPTOR_sync0(
    _: &mut VM,
    _: Option<ObjRef>,
    _: Vec<Value>,
) -> Result<Option<Value>> {
    todo!()
}

#[no_mangle]
pub(crate) fn JAVA_IO_FILEDESCRIPTOR_init_i_ds(
    _: &mut VM,
    _: Option<ObjRef>,
    _: Vec<Value>,
) -> Result<Option<Value>> {
    println!(
        "[JAVA_IO_FILEDESCRIPTOR_init_i_ds] java_file_descriptor.rs is \
        doing a noop for initIDs.");
    Ok(None)
}

#[no_mangle]
pub(crate) fn JAVA_IO_FILEDESCRIPTOR_get_handle(
    _: &mut VM,
    _: Option<ObjRef>,
    _: Vec<Value>,
) -> Result<Option<Value>> {
    if cfg!(target_os = "linux") {
        Ok(Some(Value::Long(-1)))
    } else {
        todo!()
    }
}

#[no_mangle]
pub(crate) fn JAVA_IO_FILEDESCRIPTOR_get_append(
    _: &mut VM,
    _: Option<ObjRef>,
    args: Vec<Value>,
) -> Result<Option<Value>> {
    let Value::Int(fd) = args[0] else {
        let err_msg = "Expected an integer argument to getAppend native method for java.io.FileDescriptor.";
        vm_error!("{err_msg} Got: {}", args[0].as_type_str());
    };

    let flags = unsafe {
        fcntl(fd, F_GETFL)
    };
    if flags < 0 {
        vm_error!("{}", std::io::Error::last_os_error().to_string());
    }

    Ok(Some(Value::Int((flags & O_APPEND != 0) as i32)))
}

#[no_mangle]
pub(crate) fn JAVA_IO_FILEDESCRIPTOR_close0(
    _: &mut VM,
    _: Option<ObjRef>,
    _: Vec<Value>,
) -> Result<Option<Value>> {
    todo!()
}
