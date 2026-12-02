use base64::{
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
    Engine,
};
use p256::{elliptic_curve::sec1::ToEncodedPoint, pkcs8::LineEnding, SecretKey};
use rand_core::{OsRng, RngCore};
use std::{
    env,
    error::Error,
    fs,
    io::Write,
    net::{IpAddr, Ipv4Addr, UdpSocket},
    path::Path,
    process::Command,
};
use tempfile::NamedTempFile;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const SECRETS: &str = "runtime/secrets.env";
const ADDRESS: &str = "runtime/host.env";

#[cfg(feature = "bundled")]
fn prepare_bundle() -> Result<()> {
    if Path::new("compose.yml").is_file() {
        return Ok(());
    }
    let folder = std::path::PathBuf::from(env::var("LOCALAPPDATA")?).join("Skynet");
    fs::create_dir_all(&folder)?;
    let marker = folder.join("bundle-version");
    if fs::read_to_string(&marker).ok().as_deref() != Some(env!("CARGO_PKG_VERSION")) {
        let mut archive = tempfile::Builder::new().suffix(".zip").tempfile()?;
        archive.write_all(include_bytes!(env!("SKYNET_BUNDLE")))?;
        archive.flush()?;
        run(Command::new("tar.exe")
            .arg("-xf")
            .arg(archive.path())
            .arg("-C")
            .arg(&folder))?;
        fs::write(marker, env!("CARGO_PKG_VERSION"))?;
    }
    env::set_current_dir(folder)?;
    Ok(())
}

fn run(command: &mut Command) -> Result<()> {
    let status = command.status()?;
    if !status.success() {
        return Err(format!(
            "{} exited with {status}",
            command.get_program().to_string_lossy()
        )
        .into());
    }
    Ok(())
}

fn compose() -> Command {
    let mut c = Command::new("docker");
    c.args(["compose", "--env-file", SECRETS, "--env-file", ADDRESS]);
    c
}

fn token(bytes: usize) -> String {
    let mut data = vec![0; bytes];
    OsRng.fill_bytes(&mut data);
    data.iter().map(|b| format!("{b:02x}")).collect()
}

fn secrets() -> Result<String> {
    let key = SecretKey::random(&mut OsRng);
    let private = key.to_sec1_pem(LineEnding::LF)?;
    let public = key.public_key().to_encoded_point(false);
    let mut file_key = [0; 32];
    OsRng.fill_bytes(&mut file_key);
    Ok(format!(
        "REVOLT__PUSHD__VAPID__PRIVATE_KEY={}\nREVOLT__PUSHD__VAPID__PUBLIC_KEY={}\nREVOLT__FILES__ENCRYPTION_KEY={}\nREVOLT__API__LIVEKIT__NODES__WORLDWIDE__KEY={}\nREVOLT__API__LIVEKIT__NODES__WORLDWIDE__SECRET={}\nREVOLT__RABBIT__PASSWORD={}\nREVOLT__FILES__S3__SECRET_ACCESS_KEY={}\n",
        URL_SAFE_NO_PAD.encode(private.as_bytes()), URL_SAFE_NO_PAD.encode(public.as_bytes()),
        STANDARD.encode(file_key), token(12), token(32), token(24), token(24)
    ))
}

fn save(path: &str, contents: &str, replace: bool) -> Result<()> {
    if replace && fs::read_to_string(path).is_ok_and(|existing| existing == contents) {
        return Ok(());
    }
    let mut file = NamedTempFile::new_in("runtime")?;
    file.write_all(contents.as_bytes())?;
    file.as_file().sync_all()?;
    if replace {
        file.persist(path)?;
    } else {
        file.persist_noclobber(path)?;
    }
    Ok(())
}

fn lan_ip(explicit: Option<&str>) -> Result<Ipv4Addr> {
    let ip: Ipv4Addr = match explicit {
        Some(s) => s.parse()?,
        None => {
            // Selecting the default route does not send a packet.
            let s = UdpSocket::bind("0.0.0.0:0")?;
            s.connect("192.0.2.1:9")?;
            match s.local_addr()?.ip() {
                IpAddr::V4(v) => v,
                _ => return Err("Specify the host's private IPv4 address.".into()),
            }
        }
    };
    if !ip.is_private() {
        return Err("Use the private IPv4 address of the Wi-Fi or Ethernet adapter.".into());
    }
    Ok(ip)
}

fn instance_config(ip: Ipv4Addr) -> String {
    let mut cfg = include_str!("../deploy/instance.toml").replace("@HOST@", &ip.to_string());
    for tier in ["new_user", "default"] {
        cfg.push('\n');
        cfg.push_str(&include_str!("../deploy/member-limits.toml").replace("@TIER@", tier));
    }
    cfg
}

fn configure(ip: Ipv4Addr) -> Result<()> {
    fs::create_dir_all("runtime")?;
    if !Path::new("runtime/admin.env").exists() {
        save(
            "runtime/admin.env",
            &format!("SKYNET_ADMIN_KEY={}\n", token(32)),
            false,
        )?;
    }
    if !Path::new(SECRETS).exists() {
        let project = env::var("COMPOSE_PROJECT_NAME").unwrap_or_else(|_| "skynet".into());
        let volumes = Command::new("docker")
            .args([
                "volume",
                "ls",
                "-q",
                "--filter",
                &format!("label=com.docker.compose.project={project}"),
            ])
            .output()?;
        if !volumes.status.success() {
            return Err("Start Docker Desktop with Linux containers first.".into());
        }
        if !volumes.stdout.is_empty() || Path::new(ADDRESS).exists() {
            return Err("Existing instance found. Restore runtime/secrets.env from its backup before starting.".into());
        }
        save(SECRETS, &secrets()?, false)?;
    }
    save("runtime/Revolt.toml", &instance_config(ip), true)?;
    save(ADDRESS, &format!("SKYNET_IP={ip}\n"), true)
}

fn start(ip: Ipv4Addr) -> Result<()> {
    configure(ip)?;
    if !Path::new("client/packages/stoat.js/package.json").is_file()
        || !Path::new("client/packages/solid-livekit-components/package.json").is_file()
    {
        run(Command::new("git").args(["submodule", "update", "--init", "client"]))?;
        run(Command::new("git").args([
            "-C",
            "client",
            "submodule",
            "update",
            "--init",
            "packages/stoat.js",
            "packages/solid-livekit-components",
        ]))?;
    }
    run(compose().args(["up", "-d", "--build", "--wait", "--wait-timeout", "240"]))?;
    run(compose().args([
        "cp",
        "caddy:/data/caddy/pki/authorities/local/root.crt",
        "runtime/Skynet-home.crt",
    ]))?;
    // Check the same TLS endpoint that family devices will use.
    let url = format!("https://{ip}:8443/api");
    let mut curl = Command::new("curl");
    if cfg!(windows) {
        // Private LAN certificates have no public revocation service.
        curl.arg("--ssl-revoke-best-effort");
    }
    run(curl.args([
        "--fail",
        "--silent",
        "--show-error",
        "--retry",
        "8",
        "--retry-connrefused",
        "--retry-all-errors",
        "--retry-delay",
        "2",
        "--noproxy",
        "*",
        "--cacert",
        "runtime/Skynet-home.crt",
        "--output",
        if cfg!(windows) { "NUL" } else { "/dev/null" },
        &url,
    ]))?;
    println!("Skynet is ready at https://{ip}:8443/welcome/\nShare runtime/Skynet-home.crt directly with your family. Run the invite command once for each account.");
    Ok(())
}

fn main() {
    let result = (|| -> Result<()> {
        #[cfg(feature = "bundled")]
        prepare_bundle()?;
        dispatch()
    })();
    if let Err(e) = &result {
        eprintln!("Skynet: {e}");
    }
    if cfg!(windows) && env::args().len() == 1 {
        println!("Press Enter to close this window.");
        let _ = std::io::stdin().read_line(&mut String::new());
    }
    if result.is_err() {
        std::process::exit(1);
    }
}

fn dispatch() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.first().map(String::as_str).unwrap_or("start") {
        "extract" if args.len() == 1 => {
            println!(
                "Skynet files are ready in {}",
                env::current_dir()?.display()
            );
            Ok(())
        }
        "start" if args.len() <= 2 => start(lan_ip(args.get(1).map(String::as_str))?),
        "configure" if args.len() <= 2 => configure(lan_ip(args.get(1).map(String::as_str))?),
        "invite" if args.len() == 1 => {
            let code = token(12);
            let insert = format!("db.account_invites.insertOne({{_id:'{code}'}})");
            let output = compose()
                .args([
                    "exec", "-T", "database", "mongosh", "--quiet", "revolt", "--eval", &insert,
                ])
                .output()?;
            if !output.status.success() {
                return Err(format!(
                    "Could not create an invite: {}",
                    String::from_utf8_lossy(&output.stderr)
                )
                .into());
            }
            println!("{code}");
            Ok(())
        }
        "stop" if args.len() == 1 => run(compose().arg("stop")),
        "status" if args.len() == 1 => run(compose().arg("ps")),
        _ => Err(
            "Usage: skynet [start [LAN-IP] | configure [LAN-IP] | invite | status | stop]".into(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lan_configuration_and_keys() {
        for bad in ["0.0.0.0", "127.0.0.1", "8.8.8.8", "host\nattacker"] {
            assert!(lan_ip(Some(bad)).is_err());
        }
        let ip = lan_ip(Some("192.168.1.111")).unwrap();
        let cfg = instance_config(ip);
        assert!(cfg.contains("wss://192.168.1.111:8443/livekit"));
        assert_eq!(cfg.matches("attachments = 524288000").count(), 2);
        assert!(!cfg.contains('@'));
        let keys = secrets().unwrap();
        assert_ne!(keys, secrets().unwrap());
        let file_key = keys
            .lines()
            .find_map(|s| s.strip_prefix("REVOLT__FILES__ENCRYPTION_KEY="))
            .unwrap();
        assert_eq!(STANDARD.decode(file_key).unwrap().len(), 32);
    }
}
