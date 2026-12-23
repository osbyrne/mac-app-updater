use crate::Result;
use base64::{Engine, engine::general_purpose::STANDARD};
use ed25519_dalek::{Signature, VerifyingKey};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

const KEY_PATH: &str = "Contents/Resources/update-ed25519.pub";

pub(crate) fn public_key(app: &Path) -> Result<VerifyingKey> {
    let encoded = fs::read_to_string(app.join(KEY_PATH))
        .map_err(|_| "This app is missing its update verification key")?;
    let bytes: [u8; 32] = STANDARD
        .decode(encoded.trim())?
        .try_into()
        .map_err(|_| "Invalid update key length")?;
    let key = VerifyingKey::from_bytes(&bytes)?;
    if key.is_weak() {
        return Err("Invalid update verification key".into());
    }
    Ok(key)
}

pub(crate) fn verify(app: &Path, image: &Path, digest: &str, signature: &[u8]) -> Result<()> {
    let key = public_key(app)?;
    let signature =
        Signature::from_slice(signature).map_err(|_| "Invalid Ed25519 signature length")?;
    if fs::metadata(image)?.len() > 512 * 1024 * 1024 {
        return Err("Release exceeds the 512 MiB verification limit".into());
    }
    let bytes = fs::read(image)?;
    if format!("{:x}", Sha256::digest(&bytes)) != digest {
        return Err("Release checksum mismatch".into());
    }
    key.verify_strict(&bytes, &signature)
        .map_err(|_| "Release Ed25519 signature verification failed".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    #[test]
    fn only_a_signature_by_the_installed_key_authorizes_the_exact_image() {
        let app = std::env::temp_dir().join(format!("updater-test-{}", std::process::id()));
        fs::create_dir(&app).unwrap();
        let image = app.join("release.dmg");
        let key = SigningKey::from_bytes(&[1; 32]);
        let other = SigningKey::from_bytes(&[2; 32]);
        let payload = b"example image";
        let digest = format!("{:x}", Sha256::digest(payload));
        let sig = key.sign(payload).to_bytes();
        fs::write(&image, payload).unwrap();
        assert!(verify(&app, &image, &digest, &sig).is_err());
        let path = app.join(KEY_PATH);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, STANDARD.encode(key.verifying_key().as_bytes())).unwrap();
        verify(&app, &image, &digest, &sig).unwrap();
        assert!(verify(&app, &image, &digest, &sig[..63]).is_err());
        assert!(verify(&app, &image, &digest, &other.sign(payload).to_bytes()).is_err());
        assert!(verify(&app, &image, &"0".repeat(64), &sig).is_err());
        fs::write(&image, b"tampered").unwrap();
        let forged_digest = format!("{:x}", Sha256::digest(b"tampered"));
        assert!(verify(&app, &image, &forged_digest, &sig).is_err());
        fs::remove_dir_all(app).unwrap();
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn cryptokit_signatures_interoperate_and_are_isolated_per_app() {
        let root = std::env::temp_dir().join(format!("sign-test-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let mut apps = Vec::new();
        let payload = b"same bytes across three apps";
        let digest = format!("{:x}", Sha256::digest(payload));
        for (index, name) in ["MacClean", "MacUp", "Nix App Store"].iter().enumerate() {
            let app = root.join(name);
            let path = app.join(KEY_PATH);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            let seed = [index as u8 + 1; 32];
            let public = SigningKey::from_bytes(&seed).verifying_key();
            fs::write(&path, STANDARD.encode(public.as_bytes())).unwrap();
            fs::copy(&path, app.join("update-ed25519.pub")).unwrap();
            fs::write(app.join("test.dmg"), payload).unwrap();
            let sign = |seed| {
                std::process::Command::new("/usr/bin/swift")
                    .current_dir(&app)
                    .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/sign.swift"))
                    .arg(".")
                    .env("MAC_APP_UPDATE_KEY", STANDARD.encode(seed))
                    .output()
                    .unwrap()
            };
            assert!(!sign([9; 32]).status.success());
            let signed = sign(seed);
            assert!(
                signed.status.success(),
                "{}",
                String::from_utf8_lossy(&signed.stderr)
            );
            apps.push(app);
        }
        for source in &apps {
            let sig = fs::read(source.join("test.dmg.sig")).unwrap();
            for app in &apps {
                assert_eq!(
                    verify(app, &source.join("test.dmg"), &digest, &sig).is_ok(),
                    source == app
                );
            }
        }
        fs::remove_dir_all(root).unwrap();
    }
}
