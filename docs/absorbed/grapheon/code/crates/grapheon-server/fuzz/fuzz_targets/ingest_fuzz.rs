// Fuzz target for Grapheon ingest regex parsing (WP-024, C07 L66 remediation)
// Tests the REQ/SPEC/FR/NFR regex pattern with arbitrary byte input.
//
// We avoid depending on the binary-only tracerna-server crate and instead
// fuzz the regex directly — the `extract_req_refs` function in ingest.rs
// uses the same pattern:
//
//   Regex::new(r"(?i)\b(REQ|SPEC|FR|NFR)-\d+\b")
//
// added 2026-07-08 per the 100+ pillar audit gap C07 L66.
//
// Run with:
//   cargo fuzz run ingest_fuzz -- -max_total_time=300

#![no_main]

use libfuzzer_sys::fuzz_target;
use regex::Regex;

fuzz_target!(|data: &[u8]| {
    if let Ok(body) = std::str::from_utf8(data) {
        // Exact pattern used by tracerna-server/src/ingest.rs::extract_req_refs.
        let re = Regex::new(r"(?i)\b(REQ|SPEC|FR|NFR)-\d+\b").expect("valid regex");
        let _refs: Vec<String> = re
            .find_iter(body)
            .map(|m| m.as_str().to_uppercase())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
    }
});
