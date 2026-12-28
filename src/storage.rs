use std::{env, fs, io, path::PathBuf};

use chacha20poly1305::{
    ChaCha20Poly1305, Nonce,
    aead::{Aead, Generate, KeyInit, Payload},
};

const DATA_DIR_ENV: &str = "ZWEX_DATA_DIR";
const GAMES_DIR: &str = "games";
const NONCE_LEN: usize = 12;

const SECRET: [u8; 32] = *include_bytes!("../secret.key");

fn data_dir() -> PathBuf {
    let dir = env::var_os(DATA_DIR_ENV)
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("{DATA_DIR_ENV} is not set"));

    assert!(
        dir.is_dir(),
        "{DATA_DIR_ENV} is not an existing folder: {dir:?}"
    );

    dir
}

fn games_dir() -> PathBuf {
    data_dir().join(GAMES_DIR)
}

fn cipher() -> ChaCha20Poly1305 {
    ChaCha20Poly1305::new(&SECRET.into())
}

pub fn save(name: &str, data: &[u8]) -> io::Result<()> {
    let nonce = Nonce::generate();

    let payload = Payload {
        msg: data,
        aad: name.as_bytes(),
    };

    let encrypted = cipher()
        .encrypt(&nonce, payload)
        .map_err(|_| io::Error::new(io::ErrorKind::Other, "encryption failed"))?;

    let dir = games_dir();
    match fs::create_dir(&dir) {
        Err(error) if error.kind() != io::ErrorKind::AlreadyExists => return Err(error),
        _ => {}
    }

    let temp = dir.join(format!("{name}.tmp"));
    fs::write(&temp, [nonce.as_slice(), &encrypted].concat())?;
    fs::rename(temp, dir.join(format!("{name}.dat")))
}

pub fn load(name: &str) -> Option<Vec<u8>> {
    let bytes = fs::read(games_dir().join(format!("{name}.dat"))).ok()?;

    if bytes.len() < NONCE_LEN {
        return None;
    }

    let (nonce, encrypted) = bytes.split_at(NONCE_LEN);
    let payload = Payload {
        msg: encrypted,
        aad: name.as_bytes(),
    };

    let nonce = Nonce::try_from(nonce).ok()?;

    cipher().decrypt(&nonce, payload).ok()
}

pub fn save_score(name: &str, score: u32) {
    if let Err(error) = save(name, &score.to_le_bytes()) {
        eprintln!("could not save score for {name}: {error}");
    }
}

pub fn load_score(name: &str) -> u32 {
    load(name)
        .and_then(|data| data.try_into().ok())
        .map(u32::from_le_bytes)
        .unwrap_or(0)
}
