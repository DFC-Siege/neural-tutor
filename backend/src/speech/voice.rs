use serde::Serialize;

use crate::server::configuration::Configuration;

const KOKORO_VOICES: [(&str, &str); 8] = [
    ("en", "af_heart"),
    ("es", "ef_dora"),
    ("fr", "ff_siwis"),
    ("hi", "hf_alpha"),
    ("it", "if_sara"),
    ("ja", "jf_alpha"),
    ("pt", "pf_dora"),
    ("zh", "zf_xiaobei"),
];

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum SpokenLanguages {
    None,
    Some { language_codes: Vec<&'static str> },
    All,
}

pub fn find_spoken_languages(configuration: &Configuration) -> SpokenLanguages {
    match (&configuration.speech_url, &configuration.speech_voice) {
        (None, _) => SpokenLanguages::None,
        (Some(_), Some(_)) => SpokenLanguages::All,
        (Some(_), None) => SpokenLanguages::Some {
            language_codes: KOKORO_VOICES
                .iter()
                .map(|(language, _)| *language)
                .collect(),
        },
    }
}

pub fn choose_voice<'a>(configuration: &'a Configuration, language_code: &str) -> Option<&'a str> {
    if let Some(voice) = &configuration.speech_voice {
        return Some(voice);
    }
    let spoken_language = language_code.split(['-', '_']).next()?.to_lowercase();
    KOKORO_VOICES
        .iter()
        .find(|(language, _)| *language == spoken_language)
        .map(|(_, voice)| *voice)
}
