use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use sqlx::{
    Database, Decode, Encode, Postgres, Type,
    encode::IsNull,
    error::BoxDynError,
    postgres::{PgArgumentBuffer, PgTypeInfo, PgValueRef},
};

use super::content_key::{decrypt, encrypt};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Private<Content>(pub Content);

#[derive(Debug, Clone)]
pub struct PrivateBytes(pub Vec<u8>);

impl<Content: Serialize> Private<Content> {
    pub fn seal(&self) -> anyhow::Result<Vec<u8>> {
        encrypt(&serde_json::to_vec(&self.0)?)
    }
}

impl<Content> Type<Postgres> for Private<Content> {
    fn type_info() -> PgTypeInfo {
        <Vec<u8> as Type<Postgres>>::type_info()
    }
}

impl<Content: Serialize> Encode<'_, Postgres> for Private<Content> {
    fn encode_by_ref(
        &self,
        buffer: &mut <Postgres as Database>::ArgumentBuffer,
    ) -> Result<IsNull, BoxDynError> {
        encode_bytes(self.seal()?, buffer)
    }
}

impl<Content: DeserializeOwned> Decode<'_, Postgres> for Private<Content> {
    fn decode(value: PgValueRef<'_>) -> Result<Self, BoxDynError> {
        let content = decrypt(<&[u8] as Decode<Postgres>>::decode(value)?)?;
        Ok(Self(serde_json::from_slice(&content)?))
    }
}

impl Type<Postgres> for PrivateBytes {
    fn type_info() -> PgTypeInfo {
        <Vec<u8> as Type<Postgres>>::type_info()
    }
}

impl Encode<'_, Postgres> for PrivateBytes {
    fn encode_by_ref(
        &self,
        buffer: &mut <Postgres as Database>::ArgumentBuffer,
    ) -> Result<IsNull, BoxDynError> {
        encode_bytes(encrypt(&self.0)?, buffer)
    }
}

impl Decode<'_, Postgres> for PrivateBytes {
    fn decode(value: PgValueRef<'_>) -> Result<Self, BoxDynError> {
        Ok(Self(decrypt(<&[u8] as Decode<Postgres>>::decode(value)?)?))
    }
}

fn encode_bytes(bytes: Vec<u8>, buffer: &mut PgArgumentBuffer) -> Result<IsNull, BoxDynError> {
    <Vec<u8> as Encode<Postgres>>::encode(bytes, buffer)
}

macro_rules! open_as {
    ($($content:ty),+) => {
        $(impl From<Private<$content>> for $content {
            fn from(private: Private<$content>) -> Self {
                private.0
            }
        })+
    };
}

open_as!(String, Option<String>, Value);
