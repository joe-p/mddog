use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::render::engine::Engine;
use crate::term;
use crate::term::kitty;

const IMAGE_LIMIT: Duration = Duration::from_secs(4);
const MAX_BYTES: u64 = 256 << 20;

pub struct Job {
    pub file: PathBuf,
    pub out: PathBuf,
    pub cols: u16,
    pub rows: u16,
    pub scroll: u32,
    pub dark: Option<bool>,
}

pub fn run(job: &Job) -> i32 {
    match render(job) {
        Ok((scroll, max)) => {
            let mut out = std::io::stdout().lock();
            if writeln!(out, "{scroll} {max}").and_then(|()| out.flush()).is_err() {
                return 1;
            }
            0
        }
        Err(e) => {
            eprintln!("mdd: {e}");
            1
        }
    }
}

fn render(job: &Job) -> Result<(u32, u32), String> {
    if !std::fs::metadata(&job.file).is_ok_and(|m| m.is_file()) {
        return Err(format!("{} isn't a regular file. --render reads only files", shown_path(&job.file)));
    }
    if same_file(&job.file, &job.out) {
        return Err(format!("the PNG would replace {}. Give --render another path", shown_path(&job.file)));
    }
    let desktop = job.dark.is_none().then(|| std::thread::spawn(crate::appearance::desktop_dark));
    if let Some(m) = crate::render::text::missing_fonts() {
        return Err(m.to_string());
    }
    let display = term::screen::display_scale();
    let scale = display * term::screen::zoom();
    let (cell_w, cell_h) = crate::headless::cell_size(display).unwrap_or_else(|| term::fallback_cell(display));
    let width = u32::from(job.cols) * cell_w;
    let height = u32::from(job.rows) * cell_h;
    if u64::from(width) * u64::from(height) * 4 > MAX_BYTES {
        return Err(format!("a {width}x{height} px picture is too big. Use fewer --cols or --rows"));
    }
    let engine = Engine::new(f64::from(width) / scale, scale, crate::config::font_smoothing());
    engine.set_offline(true);
    engine.set_still(true);
    engine.resize(f64::from(width) / scale, f64::from(crate::config::get().max_width.px(cell_w)) / scale);
    let mut shown = crate::appearance::Shown::new(&crate::config::get().themes);
    match (job.dark, desktop.map(std::thread::JoinHandle::join)) {
        (Some(dark), _) => shown.set_dark(dark),
        (None, Some(Ok(Some(dark)))) => shown.set_host(dark),
        _ => {}
    }
    let src = std::fs::read(&job.file).map_err(|e| format!("{}: {}", shown_path(&job.file), crate::error::io(&e)))?;
    let base = crate::render::images::base_dir(&job.file, false);
    engine.load(&String::from_utf8_lossy(&src), &base, false, shown.theme(), crate::config::get().callouts);
    if engine.pending_images() > 0 {
        engine.wait_images(IMAGE_LIMIT);
    }
    let page_rows = ((engine.layout().height * scale).ceil() as u32).div_ceil(cell_h);
    let max = page_rows.saturating_sub(u32::from(job.rows));
    let scroll = job.scroll.min(max);
    let bmp = engine.snapshot(f64::from(scroll * cell_h) / scale, f64::from(height) / scale, scale, |n| Some(vec![0; n])).ok_or("can't draw the page")?;
    let png = kitty::png(bmp.width, bmp.height, &bmp.rgba).ok_or("can't encode PNG")?;
    write(&job.out, &png).map_err(|e| format!("can't write {}: {}", shown_path(&job.out), crate::error::io(&e)))?;
    Ok((scroll, max))
}

fn same_file(a: &Path, b: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    match (std::fs::metadata(a), std::fs::metadata(b)) {
        (Ok(a), Ok(b)) => (a.dev(), a.ino()) == (b.dev(), b.ino()),
        _ => false,
    }
}

fn write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let name = path.file_name().map_or_else(Default::default, |n| n.to_string_lossy().into_owned());
    if let Some(dir) = path.parent() {
        crate::sweep::parts(if dir.as_os_str().is_empty() { Path::new(".") } else { dir });
    }
    let part = path.with_file_name(crate::sweep::part_name(&name, std::process::id()));
    let done = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&part)
        .and_then(|mut f| {
            if let Ok(m) = std::fs::metadata(path) {
                f.set_permissions(m.permissions())?;
            }
            f.write_all(bytes)
        })
        .and_then(|()| std::fs::rename(&part, path));
    if done.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    done
}

fn shown_path(p: &Path) -> String {
    term::printable(&p.display().to_string())
}
