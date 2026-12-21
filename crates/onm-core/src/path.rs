//! Host-independent lexical paths. No normalization, filesystem queries or
//! current-drive lookups are required to classify an input.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PathStyle {
    Posix,
    Windows,
}

impl PathStyle {
    pub fn is_absolute(self, input: &str) -> Result<bool, &'static str> {
        if input.len() > 16 * 1024 * 1024 {
            return Err("LIMIT");
        }
        if input.is_empty() || input.contains('\0') {
            return Err("PATH_INVALID");
        }
        Ok(match self {
            Self::Posix => input.starts_with('/'),
            Self::Windows => windows_absolute(input),
        })
    }
}

fn windows_absolute(input: &str) -> bool {
    const SEP: [char; 2] = ['/', '\\'];
    let drive =
        |text: &str| matches!(text.as_bytes(), [letter, b':', ..] if letter.is_ascii_alphabetic());
    if drive(input) {
        return input[2..].starts_with(SEP);
    }
    // A lone root separator (like a drive-relative path) depends on
    // the current drive. A UNC path needs both a server and a share.
    let Some(rest) = input.strip_prefix(SEP).and_then(|s| s.strip_prefix(SEP)) else {
        return false;
    };
    let Some((server, share)) = rest.split_once(SEP) else {
        return false;
    };
    if matches!(server, "?" | ".") {
        if drive(share) {
            return share[2..].starts_with(SEP);
        }
        if let Some((prefix, tail)) = share.split_once(SEP) {
            if prefix.eq_ignore_ascii_case("UNC") {
                return tail.split_once(SEP).is_some_and(|(host, path)| {
                    !host.is_empty() && !path.is_empty() && !path.starts_with(SEP)
                });
            }
        } else if share.eq_ignore_ascii_case("UNC") {
            return false;
        }
    }
    !server.is_empty() && !share.is_empty() && !share.starts_with(SEP)
}
