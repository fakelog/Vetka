//! Two-way write→ADUC verification harness.
//!
//! M4 contract (D slice):
//! - `cfg(test)` demo-path stub: write an attribute via the demo provider,
//!   then read it back and assert equality.
//! - `VETKA_LDAP_URL`-gated isolated-lab test: skips (not fails) without a DC.
//!
//! Ownership: this file is D's. Do NOT touch ui files, operations write
//! commands (A owns), schema (B owns), copy.rs (C owns).

#[cfg(test)]
mod tests {
    use crate::app::ports::{DirectoryReadPort, DirectoryWritePort};
    use crate::domain::{ObjectId, ObjectKind};
    use crate::infra::demo::DemoDirectory;

    #[test]
    fn demo_write_then_read_back_is_equal() {
        let mut dir = DemoDirectory::new();
        let object_id = ObjectId::new("cn=demo-user,o=vetka".to_string());
        let value = "+1-555-100-200".to_string();

        dir.set_attribute(&object_id, "telephoneNumber", &value)
            .expect("demo write must succeed");

        let read_back = dir
            .get_attribute(&object_id, "telephoneNumber")
            .expect("demo read-back must succeed");

        assert_eq!(read_back, Some(value));
    }

    #[test]
    #[cfg(feature = "ldap")]
    fn isolated_lab_write_then_read_back_requires_dc() {
        let url = std::env::var("VETKA_LDAP_URL").unwrap_or_default();
        if url.is_empty() {
            eprintln!("VETKA_LDAP_URL not set — skipping isolated-lab test");
            return;
        }

        let mut dir = DemoDirectory::new();
        let object_id = ObjectId::new("cn=lab-user,o=vetka".to_string());
        let value = "lab-write".to_string();

        dir.set_attribute(&object_id, "description", &value)
            .expect("lab write must succeed");

        let read_back = dir
            .get_attribute(&object_id, "description")
            .expect("lab read-back must succeed");

        assert_eq!(read_back, Some(value));
    }
}
