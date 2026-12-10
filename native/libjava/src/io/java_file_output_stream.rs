use sumatra_vm::{
    data_types::{object::ObjRef, value::Value},
    result::Result,
    vm::VM,
};

pub(crate) const OPEN_0_SIG: &str = "open0(Ljava/lang/String;Z)V";
pub(crate) const WRITE: &str = "write(IZ)V";
pub(crate) const WRITE_BYTES_SIG: &str = "writeBytes([BIIZ)I";
pub(crate) const INIT_IDS_SIG: &str = "initIDs()V";

#[no_mangle]
pub(crate) fn JAVA_IO_FILEOUTPUTSTREAM_open0(
    vm: &mut VM,
    this: Option<ObjRef>,
    _: Vec<Value>,
) -> Result<Option<Value>> {
    todo!()
}

#[no_mangle]
pub(crate) fn JAVA_IO_FILEOUTPUTSTREAM_write(
    vm: &mut VM,
    this: Option<ObjRef>,
    _: Vec<Value>,
) -> Result<Option<Value>> {
    todo!()
}

#[no_mangle]
pub(crate) fn JAVA_IO_FILEOUTPUTSTREAM_write_bytes(
    vm: &mut VM,
    this: Option<ObjRef>,
    _: Vec<Value>,
) -> Result<Option<Value>> {
    todo!()
}

#[no_mangle]
pub(crate) fn JAVA_IO_FILEOUTPUTSTREAM_init_i_ds(
    vm: &mut VM,
    this: Option<ObjRef>,
    _: Vec<Value>,
) -> Result<Option<Value>> {
    println!(
        "[JAVA_IO_FILEINPUTSTREAM_init_ids] java_file_input_stream.rs is not setting the ID \
        for FileInputStream.fd"
    );
    Ok(None)
}
