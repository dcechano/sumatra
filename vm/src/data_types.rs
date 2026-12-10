pub mod array;
pub mod instance_data;
pub mod object;
pub mod static_data;
pub mod value;

pub trait AsTypeStr {
    fn as_type_str(&self) -> &str;
}
