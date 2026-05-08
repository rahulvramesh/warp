use super::{SavedSshHost, SavedSshHostCommandError, SavedSshOption};

#[test]
fn builds_default_ssh_command() {
    let mut host = SavedSshHost::new("Prod", "example.com");
    host.username = Some("deploy".to_owned());

    assert_eq!(host.ssh_command().unwrap(), "ssh 'deploy@example.com'");
}

#[test]
fn builds_command_with_port_identity_and_options() {
    let mut host = SavedSshHost::new("Prod", "example.com");
    host.username = Some("deploy".to_owned());
    host.port = 2222;
    host.identity_file = Some("/Users/me/.ssh/prod key".into());
    host.extra_options = vec![SavedSshOption {
        key: "StrictHostKeyChecking".to_owned(),
        value: "accept-new".to_owned(),
    }];

    assert_eq!(
        host.ssh_command().unwrap(),
        "ssh -p 2222 -i '/Users/me/.ssh/prod key' -o 'StrictHostKeyChecking=accept-new' 'deploy@example.com'"
    );
}

#[test]
fn connection_command_announces_destination_before_ssh() {
    let mut host = SavedSshHost::new("Prod", "example.com");
    host.username = Some("deploy".to_owned());

    assert_eq!(
        host.connection_command().unwrap(),
        "printf '%s\\n' 'Connecting to deploy@example.com...'; ssh 'deploy@example.com'"
    );
}

#[test]
fn escapes_destination_and_identity_file() {
    let mut host = SavedSshHost::new("Prod", "host'withquote.example");
    host.username = Some("de'ploy".to_owned());
    host.identity_file = Some("/tmp/key'file".into());

    assert_eq!(
        host.ssh_command().unwrap(),
        "ssh -i '/tmp/key'\\''file' 'de'\\''ploy@host'\\''withquote.example'"
    );
}

#[test]
fn rejects_missing_hostname() {
    let host = SavedSshHost::new("Prod", "   ");

    assert_eq!(
        host.ssh_command().unwrap_err(),
        SavedSshHostCommandError::MissingHostname
    );
}

#[test]
fn rejects_invalid_option_keys() {
    let mut host = SavedSshHost::new("Prod", "example.com");
    host.extra_options = vec![SavedSshOption {
        key: "Proxy Command".to_owned(),
        value: "nc %h %p".to_owned(),
    }];

    assert_eq!(
        host.ssh_command().unwrap_err(),
        SavedSshHostCommandError::InvalidOptionKey("Proxy Command".to_owned())
    );
}

#[test]
fn does_not_serialize_passwords_or_passphrases() {
    let mut host = SavedSshHost::new("Prod", "example.com");
    host.password = Some("secret-password".to_owned());
    host.passphrase = Some("secret-passphrase".to_owned());

    let serialized = serde_json::to_string(&host).unwrap();

    assert!(!serialized.contains("secret-password"));
    assert!(!serialized.contains("secret-passphrase"));
    assert!(!serialized.contains("password"));
    assert!(!serialized.contains("passphrase"));
}
