// Validator (template)

pub struct Validator;

impl Validator {
    pub fn validate_srfn(srfn: &str) -> Result<(), ()> {
        if srfn.starts_with("avs.") || srfn.contains(".") {
            Ok(())
        } else {
            Err(())
        }
    }
}
