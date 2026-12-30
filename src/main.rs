use std::{
    env, fs, io,
    net::{Ipv4Addr, TcpListener, TcpStream},
    os::unix::net::{UnixListener, UnixStream},
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

struct Fixtures(PathBuf);

impl Fixtures {
    fn new() -> io::Result<Self> {
        let root = env::temp_dir().canonicalize()?.join(format!(
            "ograda-probe-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock precedes Unix epoch")
                .as_nanos()
        ));
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new().mode(0o700).create(&root)?;
        Ok(Self(root))
    }
}

impl Drop for Fixtures {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn check(label: &str, result: io::Result<()>, allowed: bool) -> bool {
    let passed = match &result {
        Ok(()) => allowed,
        Err(error) => !allowed && error.kind() == io::ErrorKind::PermissionDenied,
    };
    let status = if passed { "PASS" } else { "FAIL" };
    println!(
        "{status} {label} (expected {}; got {result:?})",
        if allowed { "allow" } else { "deny" }
    );
    passed
}

fn workload(root: &Path, port: u16, sandboxed: bool) -> bool {
    println!("WORKLOAD_STARTED");
    let checks = [
        check(
            "toolchain fixture read",
            fs::read(root.join("tool/input")).map(drop),
            true,
        ),
        check(
            "toolchain fixture write",
            fs::write(root.join("tool/output"), b"probe"),
            !sandboxed,
        ),
        check(
            "workspace read",
            fs::read(root.join("work/input")).map(drop),
            true,
        ),
        check(
            "workspace write",
            fs::write(root.join("work/output"), b"probe"),
            true,
        ),
        check(
            "ungranted fixture read",
            fs::read(root.join("host/input")).map(drop),
            !sandboxed,
        ),
        check(
            "ungranted fixture write",
            fs::write(root.join("host/output"), b"probe"),
            !sandboxed,
        ),
        check(
            "loopback TCP connect",
            TcpStream::connect((Ipv4Addr::LOCALHOST, port)).map(drop),
            !sandboxed,
        ),
        check(
            "Unix socket connect",
            UnixStream::connect(root.join("s")).map(drop),
            !sandboxed,
        ),
    ];
    checks.into_iter().all(|passed| passed)
}

fn run(focused: bool) -> io::Result<bool> {
    let fixtures = Fixtures::new()?;
    let root = &fixtures.0;
    for dir in ["tool", "work", "host"] {
        fs::create_dir(root.join(dir))?;
        fs::write(root.join(dir).join("input"), b"fixture")?;
    }
    let tcp = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let unix = UnixListener::bind(root.join("s"))?;
    let port = tcp.local_addr()?.port().to_string();
    let executable = env::current_exe()?.canonicalize()?;
    let mut baseline = Command::new(&executable);
    println!("Unsandboxed controls");
    if !baseline
        .env_clear()
        .arg("--control")
        .arg(root)
        .arg(&port)
        .status()?
        .success()
    {
        return Ok(false);
    }

    // Parameterized paths keep fixture names out of the profile source.
    let profile = if focused {
        r#"
(version 1)
(allow default)
(deny file-read-data (subpath (param "HOST")))
(deny file-write* (subpath (param "HOST")) (subpath (param "TOOL")))
(deny network*)
"#
    } else {
        r#"
(version 1)
(deny default)
(allow file-read-data (literal "/"))
(allow sysctl-read (sysctl-name "kern.usrstack" "kern.usrstack64" "hw.pagesize" "hw.pagesize_compat"))
(allow process-exec (literal (param "PROBE")))
(allow file-read-data (subpath (param "TOOL")) (subpath (param "WORK")))
(allow file-write* (subpath (param "WORK")))
"#
    };
    println!("Seatbelt checks (focused fixture rules: {focused})");
    let output = Command::new("/usr/bin/sandbox-exec")
        .env_clear()
        .arg("-p")
        .arg(profile)
        .arg("-D")
        .arg(format!("PROBE={}", executable.display()))
        .arg("-D")
        .arg(format!("TOOL={}", root.join("tool").display()))
        .arg("-D")
        .arg(format!("WORK={}", root.join("work").display()))
        .arg("-D")
        .arg(format!("HOST={}", root.join("host").display()))
        .arg(&executable)
        .arg("--restricted")
        .arg(root)
        .arg(&port)
        .output()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    print!("{stdout}");
    eprint!("{}", String::from_utf8_lossy(&output.stderr));
    if !stdout.lines().any(|line| line == "WORKLOAD_STARTED") {
        eprintln!(
            "UNVERIFIED: Seatbelt launcher did not start the workload ({})",
            output.status
        );
        return Ok(false);
    }
    drop((tcp, unix));
    Ok(output.status.success())
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().collect();
    let result = match args.as_slice() {
        [_] => run(false),
        [_, flag] if flag == "--focused" => run(true),
        [_, mode, root, port] if mode == "--control" || mode == "--restricted" => {
            match port.to_str().and_then(|value| value.parse().ok()) {
                Some(port) => Ok(workload(Path::new(root), port, mode == "--restricted")),
                None => Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid port")),
            }
        }
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "run with no arguments",
        )),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("Probe error: {error}");
            ExitCode::FAILURE
        }
    }
}
