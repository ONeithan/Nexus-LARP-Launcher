use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::ExitStatusExt;
use std::process::{Command, ExitStatus};
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::*;

pub struct GameChild {
    handle: OwnedHandle,
    pid: u32,
}

impl GameChild {
    fn handle(&self) -> HANDLE {
        HANDLE(self.handle.as_raw_handle())
    }
    pub fn id(&self) -> u32 {
        self.pid
    }
    pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        unsafe {
            match WaitForSingleObject(self.handle(), 0) {
                WAIT_TIMEOUT => Ok(None),
                WAIT_OBJECT_0 => {
                    let mut code = 0;
                    GetExitCodeProcess(self.handle(), &mut code)?;
                    Ok(Some(ExitStatus::from_raw(code)))
                }
                _ => Err(io::Error::last_os_error()),
            }
        }
    }
    pub fn kill(&mut self) -> io::Result<()> {
        unsafe {
            TerminateProcess(self.handle(), 1)?;
        }
        Ok(())
    }
}

fn wide(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(Some(0)).collect()
}

// Quote each argv element according to the Win32 C runtime rules, including trailing backslashes.
fn argument(s: &OsStr) -> Vec<u16> {
    let mut out = vec![34];
    let mut slashes = 0;
    for ch in s.encode_wide() {
        if ch == 92 {
            slashes += 1;
            continue;
        }
        out.extend(std::iter::repeat_n(
            92,
            if ch == 34 { 2 * slashes + 1 } else { slashes },
        ));
        out.push(ch);
        slashes = 0;
    }
    out.extend(std::iter::repeat_n(92, slashes * 2));
    out.push(34);
    out
}

fn duplicate(file: File) -> io::Result<OwnedHandle> {
    unsafe {
        let process = GetCurrentProcess();
        let mut copy = HANDLE::default();
        DuplicateHandle(
            process,
            HANDLE(file.as_raw_handle()),
            process,
            &mut copy,
            0,
            true,
            DUPLICATE_SAME_ACCESS,
        )?;
        Ok(OwnedHandle::from_raw_handle(copy.0))
    }
}

pub fn spawn(cmd: Command, stdout: File, stderr: File) -> io::Result<GameChild> {
    let exe = wide(cmd.get_program());
    let mut args = argument(cmd.get_program());
    for arg in cmd.get_args() {
        args.push(32);
        args.extend(argument(arg));
    }
    args.push(0);
    let cwd = cmd.get_current_dir().map(|p| wide(p.as_os_str()));
    // Keep inherited environment and apply the prepared command's removals and replacements.
    let mut env: BTreeMap<_, _> = std::env::vars_os()
        .map(|(k, v)| (k.to_ascii_uppercase(), (k, v)))
        .collect();
    for (key, value) in cmd.get_envs() {
        let normalized = key.to_ascii_uppercase();
        match value {
            Some(v) => {
                env.insert(normalized, (key.to_owned(), v.to_owned()));
            }
            None => {
                env.remove(&normalized);
            }
        }
    }
    let mut block = Vec::new();
    for (_, (name, value)) in env {
        let mut entry = OsString::from(name);
        entry.push("=");
        entry.push(value);
        block.extend(wide(&entry));
    }
    block.push(0);
    if args[..args.len() - 1].contains(&0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "NUL in game arguments",
        ));
    }
    let files = [
        duplicate(File::open("NUL")?)?,
        duplicate(stdout)?,
        duplicate(stderr)?,
    ];
    let handles = files.each_ref().map(|h| HANDLE(h.as_raw_handle()));
    unsafe {
        let mut size = 0;
        let _ = InitializeProcThreadAttributeList(
            LPPROC_THREAD_ATTRIBUTE_LIST::default(),
            1,
            0,
            &mut size,
        );
        let mut storage = vec![0usize; size.div_ceil(size_of::<usize>())];
        let attrs = LPPROC_THREAD_ATTRIBUTE_LIST(storage.as_mut_ptr().cast());
        InitializeProcThreadAttributeList(attrs, 1, 0, &mut size)?;
        let start = (|| -> windows::core::Result<PROCESS_INFORMATION> {
            UpdateProcThreadAttribute(
                attrs,
                0,
                PROC_THREAD_ATTRIBUTE_HANDLE_LIST as usize,
                Some(handles.as_ptr().cast()),
                size_of_val(&handles),
                None,
                None,
            )?;
            let mut startup = STARTUPINFOEXW::default();
            startup.lpAttributeList = attrs;
            startup.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
            startup.StartupInfo.dwFlags = STARTF_FORCEOFFFEEDBACK | STARTF_USESTDHANDLES;
            [
                startup.StartupInfo.hStdInput,
                startup.StartupInfo.hStdOutput,
                startup.StartupInfo.hStdError,
            ] = handles;
            let mut pi = PROCESS_INFORMATION::default();
            CreateProcessW(
                PCWSTR(exe.as_ptr()),
                PWSTR(args.as_mut_ptr()),
                None,
                None,
                true,
                CREATE_NO_WINDOW | EXTENDED_STARTUPINFO_PRESENT | CREATE_UNICODE_ENVIRONMENT,
                Some(block.as_ptr().cast()),
                cwd.as_ref().map_or(PCWSTR::null(), |d| PCWSTR(d.as_ptr())),
                &startup.StartupInfo,
                &mut pi,
            )?;
            Ok(pi)
        })();
        DeleteProcThreadAttributeList(attrs);
        let pi = start?;
        let _ = CloseHandle(pi.hThread);
        Ok(GameChild {
            handle: OwnedHandle::from_raw_handle(pi.hProcess.0),
            pid: pi.dwProcessId,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn launches_helper_with_redirected_output_and_exit_code() {
        let root = std::env::temp_dir().join(format!("nexus-process-test-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let out = root.join("stdout");
        let err = root.join("stderr");
        let script = root.join("child script.ps1");
        std::fs::write(&script,"param([string]$InputValue)\n[Console]::Out.Write($InputValue + $env:NEXUS_FIXTURE)\n[Console]::Error.Write('err')\nexit 17").unwrap();
        let mut cmd = Command::new(
            std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap())
                .join("System32/WindowsPowerShell/v1.0/powershell.exe"),
        );
        cmd.current_dir(&root)
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
            ])
            .arg(script)
            .arg("two words")
            .env("NEXUS_FIXTURE", " sent");
        let mut child = spawn(
            cmd,
            File::create(&out).unwrap(),
            File::create(&err).unwrap(),
        )
        .unwrap();
        let status = loop {
            if let Some(s) = child.try_wait().unwrap() {
                break s;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        assert_eq!(status.code(), Some(17));
        assert_eq!(std::fs::read_to_string(out).unwrap(), "two words sent");
        assert_eq!(std::fs::read_to_string(err).unwrap(), "err");
        std::fs::remove_dir_all(root).unwrap();
    }
}
