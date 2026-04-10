use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy)]
pub struct Embedding {
    #[serde(with = "i8_384")]
    pub vec: [i8; 384],
}

mod i8_384 {
    use serde::{Deserializer, Serializer};

    pub fn serialize<S>(arr: &[i8; 384], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let bytes: &[u8] = unsafe {
            std::slice::from_raw_parts(arr.as_ptr() as *const u8, 384)
        };
        serializer.serialize_bytes(bytes)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<[i8; 384], D::Error>
    where
        D: Deserializer<'de>,
    {
        let bytes: &[u8] = serde_bytes::deserialize(deserializer)?;
        if bytes.len() != 384 {
            return Err(serde::de::Error::custom("mauvaise longueur de bytes"));
        }
        let mut out = [0i8; 384];
        for (i, &b) in bytes.iter().enumerate() {
            out[i] = b as i8;
        }
        Ok(out)
    }
}

impl Embedding {
    pub fn from_f32(v: &[f32; 384]) -> Self {
        let mut vec = [0i8; 384];
        for (i, &x) in v.iter().enumerate() {
            vec[i] = (x * 127.0).round().clamp(-128.0, 127.0) as i8;
        }
        Self { vec }
    }

    pub fn to_f32(&self) -> [f32; 384] {
        let mut out = [0.0f32; 384];
        for (i, &x) in self.vec.iter().enumerate() {
            out[i] = x as f32 / 127.0;
        }
        out
    }
}