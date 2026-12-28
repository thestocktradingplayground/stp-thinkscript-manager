mod database;

use serde::Serialize;
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Clone)]
struct ScriptEntry {
    id: i64,
    name: String,
    uuid: String,
    #[serde(rename = "type")]
    script_type: String,
    version: String,
    source: String,
    chars: usize,
    hash: String,
    origin: String,
    tags: String,
    notes: String,
    version_num: i64,
}

#[derive(Serialize)]
struct ScanResult {
    total: i64,
    new: i64,
    modified: i64,
    unchanged: i64,
}

struct RawEntry {
    name: String,
    uuid: String,
    script_type: String,
    version: String,
    source: Option<String>,
    original_encoded: String,
    encoding_format: String,
    decode_error: Option<String>,
    content_hash: Option<String>,
    original_hash: String,
}

// ---- XML Parsing (read-only) ----

fn extract_attr(element: &str, attr: &str) -> Option<String> {
    let pattern = format!("{}=\"", attr);
    let start = element.find(&pattern)? + pattern.len();
    let end = element[start..].find('"')? + start;
    Some(element[start..end].to_string())
}

fn decode_base64(input: &str) -> Result<String, String> {
    let bytes = base64_decode(input)?;
    String::from_utf8(bytes).map_err(|e| format!("UTF-8 error: {}", e))
}

fn base64_decode(input: &str) -> Result<Vec<u8>, String> {
    let input = input.trim();
    let mut bytes = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf: u32 = 0;
    let mut bits: u32 = 0;
    for c in input.bytes() {
        let val = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62, b'/' => 63, b'=' => break,
            b'\n' | b'\r' | b' ' | b'\t' => continue,
            _ => return Err(format!("Invalid base64: {}", c as char)),
        };
        buf = (buf << 6) | val as u32;
        bits += 6;
        if bits >= 8 { bits -= 8; bytes.push((buf >> bits) as u8); buf &= (1 << bits) - 1; }
    }
    Ok(bytes)
}

fn sha256_hex(input: &str) -> String {
    use std::fmt::Write;
    let hash = sha256(input.as_bytes());
    let mut hex = String::with_capacity(64);
    for b in hash.iter() { write!(hex, "{:02X}", b).unwrap(); }
    hex
}

fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
        0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
        0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
        0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
        0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
        0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
        0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
        0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19];
    let bit_len = (data.len() as u64) * 8;
    let mut padded = data.to_vec();
    padded.push(0x80);
    while (padded.len() % 64) != 56 { padded.push(0); }
    padded.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in padded.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 { w[i] = u32::from_be_bytes([chunk[i*4],chunk[i*4+1],chunk[i*4+2],chunk[i*4+3]]); }
        for i in 16..64 {
            let s0 = w[i-15].rotate_right(7) ^ w[i-15].rotate_right(18) ^ (w[i-15] >> 3);
            let s1 = w[i-2].rotate_right(17) ^ w[i-2].rotate_right(19) ^ (w[i-2] >> 10);
            w[i] = w[i-16].wrapping_add(s0).wrapping_add(w[i-7]).wrapping_add(s1);
        }
        let (mut a,mut b,mut c,mut d,mut e,mut f,mut g,mut hh) = (h[0],h[1],h[2],h[3],h[4],h[5],h[6],h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh=g; g=f; f=e; e=d.wrapping_add(t1); d=c; c=b; b=a; a=t1.wrapping_add(t2);
        }
        h[0]=h[0].wrapping_add(a); h[1]=h[1].wrapping_add(b); h[2]=h[2].wrapping_add(c); h[3]=h[3].wrapping_add(d);
        h[4]=h[4].wrapping_add(e); h[5]=h[5].wrapping_add(f); h[6]=h[6].wrapping_add(g); h[7]=h[7].wrapping_add(hh);
    }
    let mut result = [0u8; 32];
    for i in 0..8 { result[i*4..i*4+4].copy_from_slice(&h[i].to_be_bytes()); }
    result
}

fn decode_html_entities(input: &str) -> String {
    input.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">")
        .replace("&quot;", "\"").replace("&apos;", "'")
        .replace("&#10;", "\n").replace("&#13;", "\r").replace("&#9;", "\t")
}

// ---- TOS Cache Parsers (all read-only) ----

fn find_tos_dir_windows() -> Option<PathBuf> {
    let local = dirs::data_local_dir()?;
    let tos_dir = local.join("thinkorswim");
    if tos_dir.is_dir() { Some(tos_dir) } else { None }
}

fn find_main_cache(tos_dir: &PathBuf) -> Option<PathBuf> {
    for entry in fs::read_dir(tos_dir).ok()?.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("cache.") && name.ends_with(".xml") && !name.contains("custom_quotes") {
            return Some(entry.path());
        }
    }
    None
}

fn find_custom_quotes_cache(tos_dir: &PathBuf) -> Option<PathBuf> {
    for entry in fs::read_dir(tos_dir).ok()?.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("custom_quotes_cache.") && name.ends_with(".xml") {
            return Some(entry.path());
        }
    }
    None
}

fn load_all_scripts_from_cache() -> Vec<ScriptEntry> {
    let mut all = Vec::new();
    let tos_dir = match find_tos_dir_windows() {
        Some(d) => d,
        None => return all,
    };

    // Studies + Strategies from main cache
    if let Some(cache_path) = find_main_cache(&tos_dir) {
        if let Ok(content) = fs::read_to_string(&cache_path) {
            let mut pos = 0;
            while let Some(start) = content[pos..].find(" CODE=\"") {
                let abs_start = pos + start;
                let elem_start = match content[..abs_start].rfind('<') { Some(p) => p, None => { pos = abs_start+1; continue; } };
                let elem_end = match content[abs_start..].find("/>") { Some(p) => abs_start+p+2, None => { pos = abs_start+1; continue; } };
                let element = &content[elem_start..elem_end];
                let code = extract_attr(element, "CODE").unwrap_or_default();
                let name = extract_attr(element, "NAME").unwrap_or_default();
                let uuid = extract_attr(element, "UUID").unwrap_or_default();
                let st = extract_attr(element, "TYPE").unwrap_or_default();
                let ver = extract_attr(element, "VERSION").unwrap_or_default();
                if st == "I" || st == "S" {
                    let source = decode_base64(&code).unwrap_or_else(|_| format!("# [DECODE FAILED]\n# {} chars", code.len()));
                    let chars = source.len();
                    let hash = sha256_hex(&source);
                    all.push(ScriptEntry { id: all.len() as i64 + 1, name, uuid, script_type: st, version: ver, source, chars, hash, origin: "tos_cache".into(), tags: "[]".into(), notes: String::new(), version_num: 1 });
                }
                pos = elem_end;
            }
        }
    }

    // Custom Quotes
    if let Some(qp) = find_custom_quotes_cache(&tos_dir) {
        if let Ok(content) = fs::read_to_string(&qp) {
            let mut pos = 0;
            while let Some(start) = content[pos..].find("<QUOTE-") {
                let abs_start = pos + start;
                let elem_end = match content[abs_start..].find("/>") { Some(p) => abs_start+p+2, None => { pos = abs_start+1; continue; } };
                let element = &content[abs_start..elem_end];
                let code_raw = extract_attr(element, "CODE").unwrap_or_default();
                let name = extract_attr(element, "NAME").unwrap_or_default();
                let ver = extract_attr(element, "VERSION").unwrap_or_default();
                let agg = extract_attr(element, "AGG_PERIOD").unwrap_or_default();
                if !code_raw.is_empty() && !name.is_empty() {
                    let source = decode_html_entities(&code_raw);
                    let chars = source.len();
                    let hash = sha256_hex(&source);
                    let qid = element.split_whitespace().next().unwrap_or("").trim_start_matches('<');
                    all.push(ScriptEntry { id: all.len() as i64 + 1, name, uuid: format!("{} (agg: {})", qid, agg), script_type: "Q".into(), version: ver, source, chars, hash, origin: "tos_cache".into(), tags: "[]".into(), notes: String::new(), version_num: 1 });
                }
                pos = elem_end;
            }
        }
    }

    // Stock Hacker Scans from workspace files
    let mut seen = std::collections::HashSet::new();
    if let Ok(entries) = fs::read_dir(&tos_dir) {
        for entry in entries.flatten() {
            let fname = entry.file_name().to_string_lossy().to_string();
            if !fname.starts_with("workspace.") || !fname.ends_with(".xml") { continue; }
            let content = match fs::read_to_string(entry.path()) { Ok(c) => c, Err(_) => continue };
            let mut pos = 0;
            while let Some(start) = content[pos..].find("THINKSCRIPT_NEW_FILTER_?") {
                let abs_start = pos + start + "THINKSCRIPT_NEW_FILTER_?".len();
                let remaining = &content[abs_start..];
                let end_marker = match remaining.find("_?") { Some(p) => p, None => { pos = abs_start+1; continue; } };
                let code_raw = &content[abs_start..abs_start+end_marker];
                let tf_start = abs_start + end_marker + 2;
                let tf_end = content[tf_start..].find(';').map(|p| tf_start+p).unwrap_or(tf_start+3);
                let tf = content[tf_start..tf_end].to_string();
                let decoded = decode_html_entities(code_raw).replace("|$", "\n");
                if decoded.trim().is_empty() { pos = tf_end; continue; }
                let hash = sha256_hex(&decoded);
                if seen.contains(&hash) { pos = tf_end; continue; }
                seen.insert(hash.clone());
                let scan_name = decoded.lines()
                    .find(|l| { let t = l.trim().trim_start_matches('#').trim(); !t.is_empty() && !t.starts_with('=') && !t.starts_with('-') })
                    .map(|l| l.trim().trim_start_matches('#').trim().chars().take(80).collect::<String>())
                    .unwrap_or_else(|| "Unnamed Scan".into());
                let ws = fname.trim_start_matches("workspace.").trim_end_matches(".xml");
                let chars = decoded.len();
                all.push(ScriptEntry { id: all.len() as i64 + 1, name: scan_name, uuid: format!("workspace: {} (tf: {})", ws, tf), script_type: "SC".into(), version: tf, source: decoded, chars, hash, origin: "tos_cache".into(), tags: "[]".into(), notes: String::new(), version_num: 1 });
                pos = tf_end;
            }
        }
    }

    all.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    all
}

// ---- Tauri Commands ----

#[tauri::command]
fn get_scripts() -> Result<Vec<ScriptEntry>, String> {
    let scripts = load_all_scripts_from_cache();
    if scripts.is_empty() {
        Err("No TOS installation found".into())
    } else {
        Ok(scripts)
    }
}

#[tauri::command]
fn scan_tos() -> Result<ScanResult, String> {
    let scripts = load_all_scripts_from_cache();
    Ok(ScanResult { total: scripts.len() as i64, new: scripts.len() as i64, modified: 0, unchanged: 0 })
}

#[tauri::command]
fn export_script(name: String, script_type: String, source: String, export_path: String) -> Result<String, String> {
    let suffix = if script_type == "S" { "STRATEGY" } else if script_type == "SC" { "SCAN" } else { "STUDY" };
    let clean_name: String = name.chars().filter(|c| !c.is_whitespace()).collect();
    let filename = format!("{}{}.ts", clean_name, suffix);

    let export_dir = PathBuf::from(&export_path);
    if !export_dir.is_dir() {
        return Err(format!("Directory does not exist: {}", export_path));
    }

    let filepath = export_dir.join(&filename);
    if filepath.exists() {
        return Err(format!("File already exists: {}. Rename or remove it first.", filepath.display()));
    }

    fs::write(&filepath, &source).map_err(|e| format!("Write failed: {}", e))?;

    // Verify
    let written = fs::read_to_string(&filepath).map_err(|e| format!("Verify failed: {}", e))?;
    if written != source {
        return Err("Verification failed: content mismatch".to_string());
    }

    Ok(format!("Exported {} ({} chars) to {}", filename, source.len(), export_dir.display()))
}

#[tauri::command]
fn export_all_zip(export_path: String) -> Result<String, String> {
    let scripts = load_all_scripts_from_cache();
    if scripts.is_empty() {
        return Err("No scripts to export".to_string());
    }

    let zip_path = PathBuf::from(&export_path);
    if zip_path.exists() {
        return Err(format!("File already exists: {}", export_path));
    }

    let file = fs::File::create(&zip_path).map_err(|e| format!("Cannot create ZIP: {}", e))?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    let mut count = 0;
    for s in &scripts {
        let suffix = if s.script_type == "S" { "STRATEGY" } else if s.script_type == "SC" { "SCAN" } else if s.script_type == "Q" { "COLUMN" } else { "STUDY" };
        let clean_name: String = s.name.chars().filter(|c| !c.is_whitespace()).collect();
        let folder = match s.script_type.as_str() {
            "S" => "Strategies",
            "Q" => "Columns",
            "SC" => "Scans",
            _ => "Studies",
        };
        let filename = format!("{}/{}{}.ts", folder, clean_name, suffix);

        zip.start_file(&filename, options).map_err(|e| format!("ZIP error: {}", e))?;
        use std::io::Write;
        zip.write_all(s.source.as_bytes()).map_err(|e| format!("Write error: {}", e))?;
        count += 1;
    }

    zip.finish().map_err(|e| format!("ZIP finish error: {}", e))?;

    let size = fs::metadata(&zip_path).map(|m| m.len()).unwrap_or(0);
    Ok(format!("Exported {} scripts to ZIP ({:.1} MB)", count, size as f64 / 1024.0 / 1024.0))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![get_scripts, scan_tos, export_script, export_all_zip])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
