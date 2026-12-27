use serde::Serialize;

const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const LENGTH: usize = 32;
const GROUP_LENGTH: usize = 4;

#[derive(Debug, PartialEq, Eq)]
pub struct RecoveryCode(String);

impl RecoveryCode {
    pub fn generate() -> Self {
        let random_bytes = rand::random::<[u8; LENGTH]>();
        let characters = random_bytes.map(|byte| ALPHABET[usize::from(byte % 32)]);
        Self(characters.map(char::from).iter().collect())
    }

    pub fn parse(text: &str) -> Option<Self> {
        let code: String = text
            .chars()
            .filter(|character| character.is_alphanumeric())
            .map(|character| match character.to_ascii_uppercase() {
                'O' => '0',
                'I' | 'L' => '1',
                character => character,
            })
            .collect();
        (code.len() == LENGTH).then_some(Self(code))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn describe(&self) -> String {
        let characters: Vec<char> = self.0.chars().collect();
        let groups: Vec<String> = characters
            .chunks(GROUP_LENGTH)
            .map(String::from_iter)
            .collect();
        groups.join("-")
    }
}

impl Serialize for RecoveryCode {
    fn serialize<Serializer: serde::Serializer>(
        &self,
        serializer: Serializer,
    ) -> Result<Serializer::Ok, Serializer::Error> {
        serializer.serialize_str(&self.describe())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_is_recognized_however_it_is_typed() {
        let code = RecoveryCode::generate();
        let written = code.describe();
        assert_eq!(written.len(), 39);
        for typed in [
            written.clone(),
            written.to_lowercase().replace('-', " "),
            written.replace('0', "o").replace('1', "l"),
        ] {
            assert_eq!(RecoveryCode::parse(&typed).as_ref(), Some(&code));
        }
        assert_eq!(RecoveryCode::parse(&written[1..]), None);
    }
}
