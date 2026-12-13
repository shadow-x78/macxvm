// MacXVM - guest Metal support probe (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use crate::ssh::SshTarget;
use crate::GuestError;

pub const TRIANGLE_SWIFT: &str = include_str!("../assets/metal_probe.swift");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetalProbe {
    pub ok: bool,
    pub evidence: String,
}

pub fn triangle(target: &SshTarget) -> Result<MetalProbe, GuestError> {
    let script = format!(
        "set -eu
cat > /tmp/macxvm-metal.swift <<'MACXVM_SWIFT'
{}
MACXVM_SWIFT
if command -v xcrun >/dev/null 2>&1; then
  xcrun swiftc -O /tmp/macxvm-metal.swift -o /tmp/macxvm-metal
else
  swiftc -O /tmp/macxvm-metal.swift -o /tmp/macxvm-metal
fi
/tmp/macxvm-metal
",
        TRIANGLE_SWIFT.trim()
    );
    let output = target.run_script(&script)?;
    let line = output
        .lines()
        .rev()
        .map(str::trim)
        .find(|line| line.starts_with("METAL_"))
        .unwrap_or("METAL_NO_OUTPUT");
    Ok(MetalProbe {
        ok: line.starts_with("METAL_TRIANGLE_OK"),
        evidence: line.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_triangle_source_is_embedded() {
        assert!(TRIANGLE_SWIFT.contains("MTLCreateSystemDefaultDevice"));
        assert!(TRIANGLE_SWIFT.contains("METAL_TRIANGLE_OK"));
    }
}
