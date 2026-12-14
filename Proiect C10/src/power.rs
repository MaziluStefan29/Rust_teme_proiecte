use clap::ValueEnum;
use std::fmt;
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Operation {
    Shutdown,
    Reboot,
    Sleep,
    Hibernate,
}

impl fmt::Display for Operation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Operation::Shutdown => "shutdown",
            Operation::Reboot => "reboot",
            Operation::Sleep => "sleep",
            Operation::Hibernate => "hibernate",
        };
        write!(f, "{name}")
    }
}

pub fn build_command(
    operation: Operation,
) -> Result<(&'static str, &'static [&'static str]), String> {
    #[cfg(target_os = "windows")]
    {
        match operation {
            Operation::Shutdown => Ok(("shutdown", &["/s", "/t", "0"])),
            Operation::Reboot => Ok(("shutdown", &["/r", "/t", "0"])),
            Operation::Hibernate => Ok(("shutdown", &["/h"])),
            Operation::Sleep => Ok((
                "powershell",
                &[
                    "-NoProfile",
                    "-Command",
                    "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.Application]::SetSuspendState([System.Windows.Forms.PowerState]::Suspend, $false, $false)",
                ],
            )),
        }
    }

    #[cfg(target_os = "linux")]
    {
        match operation {
            Operation::Shutdown => Ok(("systemctl", &["poweroff"])),
            Operation::Reboot => Ok(("systemctl", &["reboot"])),
            Operation::Sleep => Ok(("systemctl", &["suspend"])),
            Operation::Hibernate => Ok(("systemctl", &["hibernate"])),
        }
    }

    #[cfg(target_os = "macos")]
    {
        match operation {
            Operation::Shutdown => Ok((
                "osascript",
                &["-e", "tell app \"System Events\" to shut down"],
            )),
            Operation::Reboot => Ok((
                "osascript",
                &["-e", "tell app \"System Events\" to restart"],
            )),
            Operation::Sleep => Ok(("pmset", &["sleepnow"])),
            Operation::Hibernate => {
                Ok(("sh", &["-c", "pmset -a hibernatemode 25 && pmset sleepnow"]))
            }
        }
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    {
        let _ = operation;
        Err("Sistemul de operare curent nu este suportat.".to_string())
    }
}

pub fn execute_operation(operation: Operation, dry_run: bool) -> Result<(), String> {
    let (program, args) = build_command(operation)?;

    if dry_run {
        println!(
            "[DRY RUN] S-ar executa comanda: {} {}",
            program,
            args.join(" ")
        );
        return Ok(());
    }

    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("Nu s-a putut porni comanda '{program}': {e}"))?;

    if output.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let details = if stderr.is_empty() {
            "fără detalii (verifică permisiunile de administrator/sudo sau suportul de hibernare)"
                .to_string()
        } else {
            stderr
        };

        Err(format!(
            "Comanda '{} {}' a eșuat (cod {:?}): {}",
            program,
            args.join(" "),
            output.status.code(),
            details
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_operations_have_commands_on_supported_os() {
        let ops = [
            Operation::Shutdown,
            Operation::Reboot,
            Operation::Sleep,
            Operation::Hibernate,
        ];

        for op in ops {
            let cmd = build_command(op);
            assert!(cmd.is_ok(), "Operația {op} ar trebui să fie suportată.");
        }
    }
}
