use inkvault_core::{
    VaultRelativePath,
    vault::storage::{
        OxcryptFormat8Factory, StorageEntryKind, VaultStorage, create_encrypted_vault,
        open_encrypted_vault,
    },
};
use tempfile::tempdir;
use zeroize::Zeroizing;

fn passphrase() -> Zeroizing<String> {
    Zeroizing::new("correct horse battery staple for inkvault".to_owned())
}

#[test]
fn format8_provider_creates_reopens_and_round_trips_unicode_and_binary_objects() {
    let parent = tempdir().unwrap();
    let destination = parent.path().join("Private.inkvault");
    let factory = OxcryptFormat8Factory;
    let opened =
        create_encrypted_vault(&factory, &destination, passphrase(), passphrase()).unwrap();

    let folder = VaultRelativePath("Заметки".into());
    opened.storage.create_folder(&folder).unwrap();
    let note = VaultRelativePath("Заметки/Привет.md".into());
    let source = b"\xef\xbb\xbf# Secret\r\nbody\r\n";
    opened.storage.create_file(&note, source).unwrap();
    let image = VaultRelativePath("Заметки/pixel.png".into());
    let png = [
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f,
        0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0b, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8,
        0xcf, 0xc0, 0xf0, 0x1f, 0x00, 0x05, 0x00, 0x01, 0xff, 0x89, 0x99, 0x3d, 0x1d, 0x00, 0x00,
        0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];
    opened.storage.create_file(&image, &png).unwrap();
    assert_eq!(opened.storage.read(&note).unwrap().bytes.as_ref(), source);
    assert!(matches!(
        opened.storage.read(&image).unwrap().kind,
        StorageEntryKind::Image(_)
    ));
    drop(opened);

    let reopened = open_encrypted_vault(&factory, &destination, passphrase()).unwrap();
    assert_eq!(reopened.storage.read(&note).unwrap().bytes.as_ref(), source);
    assert_eq!(
        reopened.storage.read(&image).unwrap().bytes.as_ref(),
        png.as_slice()
    );
}

#[test]
fn format8_provider_rejects_a_wrong_passphrase_without_mutating_the_container() {
    let parent = tempdir().unwrap();
    let destination = parent.path().join("Private.inkvault");
    let factory = OxcryptFormat8Factory;
    let opened =
        create_encrypted_vault(&factory, destination.as_path(), passphrase(), passphrase())
            .unwrap();
    opened
        .storage
        .create_file(&VaultRelativePath("private.md".into()), b"never expose me")
        .unwrap();
    drop(opened);
    let before = std::fs::read_dir(destination.join("d")).unwrap().count();

    let result = open_encrypted_vault(
        &factory,
        destination.as_path(),
        Zeroizing::new("definitely the wrong passphrase".to_owned()),
    );
    assert!(
        result.is_err(),
        "a wrong passphrase must never unlock a vault"
    );
    assert_eq!(
        std::fs::read_dir(destination.join("d")).unwrap().count(),
        before
    );
}
