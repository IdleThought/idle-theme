//! Minimal pure-Rust SemVer and Cargo version-requirement helpers for `IT022` and `audit-deps`.

/// Parsed numeric components of a Cargo version requirement comparator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParsedVersion {
    pub major: u64,
    pub minor: Option<u64>,
    pub patch: Option<u64>,
    pub exact: bool,
}

impl ParsedVersion {
    /// Returns the normalized `(major, minor, patch)` tuple filling omitted parts with `0`.
    #[must_use]
    pub const fn as_triple(self) -> (u64, u64, u64) {
        let minor = match self.minor {
            Some(v) => v,
            None => 0,
        };
        let patch = match self.patch {
            Some(v) => v,
            None => 0,
        };
        (self.major, minor, patch)
    }

    /// Returns Cargo's semver compatibility track `(major, 0, 0)` / `(0, minor, 0)` / `(0, 0, patch)`.
    #[must_use]
    pub const fn compat_track(self) -> (u64, u64, u64) {
        let (maj, min, pat) = self.as_triple();
        compat_track(maj, min, pat)
    }
}

/// Computes Cargo's compatibility track for a concrete `(major, minor, patch)` tuple.
#[must_use]
pub const fn compat_track(maj: u64, min: u64, pat: u64) -> (u64, u64, u64) {
    if maj > 0 {
        (maj, 0, 0)
    } else if min > 0 {
        (0, min, 0)
    } else {
        (0, 0, pat)
    }
}

/// Parses the first comparator of a Cargo version requirement string.
#[must_use]
pub fn parse_version_req(raw: &str) -> Option<ParsedVersion> {
    let first = raw.split(',').next()?.trim();
    if first.is_empty() {
        return None;
    }
    let (exact, rest) = if let Some(tail) = first.strip_prefix(">=") {
        (false, tail)
    } else if let Some(tail) = first.strip_prefix("<=") {
        (false, tail)
    } else if let Some(tail) = first.strip_prefix('=') {
        (true, tail)
    } else if let Some(tail) = first
        .strip_prefix('^')
        .or_else(|| first.strip_prefix('~'))
        .or_else(|| first.strip_prefix('>'))
        .or_else(|| first.strip_prefix('<'))
    {
        (false, tail)
    } else {
        (false, first)
    };

    let core = rest.trim().split(['-', '+']).next()?.trim();
    if core.is_empty() {
        return None;
    }
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = match parts.next() {
        None | Some("*") => None,
        Some(seg) => Some(seg.parse::<u64>().ok()?),
    };
    let patch = match parts.next() {
        None | Some("*") => None,
        Some(seg) => Some(seg.parse::<u64>().ok()?),
    };
    if parts.next().is_some() {
        return None;
    }
    Some(ParsedVersion {
        major,
        minor,
        patch,
        exact,
    })
}

/// Parses a concrete `Cargo.lock` version string into `(major, minor, patch)`.
#[must_use]
pub fn parse_lock_version(raw: &str) -> Option<(u64, u64, u64)> {
    let core = raw.trim().split(['-', '+']).next()?.trim();
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

/// Checks whether `declared` satisfies a pinned requirement (`"0.7"`, `"0.7.10"`, or `"=0.7.10"`).
#[must_use]
pub fn version_matches_pin(declared: &str, expected: &str) -> bool {
    let Some(exp) = parse_version_req(expected) else {
        return declared.trim() == expected.trim();
    };
    let Some(dec) = parse_version_req(declared) else {
        return false;
    };
    if exp.exact {
        return dec.as_triple() == exp.as_triple();
    }
    if dec.major != exp.major {
        return false;
    }
    if let Some(em) = exp.minor
        && dec.minor != Some(em)
    {
        return false;
    }
    if let Some(ep) = exp.patch
        && dec.patch != Some(ep)
    {
        return false;
    }
    true
}

/// Checks whether `declared` is greater than or equal to `minimum`.
#[must_use]
pub fn version_meets_min(declared: &str, minimum: &str) -> bool {
    let (Some(dec), Some(min)) = (parse_version_req(declared), parse_version_req(minimum)) else {
        return false;
    };
    dec.as_triple() >= min.as_triple()
}

/// Returns `true` when two declared version specs target incompatible SemVer tracks.
#[must_use]
pub fn versions_have_major_drift(a: &str, b: &str) -> bool {
    match (parse_version_req(a), parse_version_req(b)) {
        (Some(pa), Some(pb)) => pa.compat_track() != pb.compat_track(),
        _ => a.trim() != b.trim(),
    }
}
