use super::content_key::calculate_keyed_code;

pub fn fingerprint_category(name: &str) -> sqlx::Result<Vec<u8>> {
    calculate_fingerprint("category", &name.to_lowercase())
}

pub fn fingerprint_title(title: &str) -> sqlx::Result<Vec<u8>> {
    calculate_fingerprint("subject", &title.to_lowercase())
}

pub fn fingerprint_address(url: &str) -> sqlx::Result<Vec<u8>> {
    calculate_fingerprint("source", url)
}

pub fn fingerprint_file(name: &str, text: &str) -> sqlx::Result<Vec<u8>> {
    calculate_fingerprint("file", &format!("{name}\0{text}"))
}

pub fn fingerprint_card(
    language_code: Option<&str>,
    category: &str,
    front: &str,
) -> sqlx::Result<Vec<u8>> {
    let language_code = language_code.unwrap_or_default();
    let card = format!("{language_code}\0{category}\0{front}").to_lowercase();
    calculate_fingerprint("card", &card)
}

fn calculate_fingerprint(kind: &str, text: &str) -> sqlx::Result<Vec<u8>> {
    calculate_keyed_code(b"fingerprints", format!("{kind}\0{text}").as_bytes())
        .map(|fingerprint| fingerprint.to_vec())
        .map_err(|error| sqlx::Error::Encode(error.into()))
}
