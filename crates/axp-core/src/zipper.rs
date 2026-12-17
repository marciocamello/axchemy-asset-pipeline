//! Zip da pasta do projeto em streaming (D-026): escreve direto no stdin do `rclone rcat`,
//! sem arquivo temporário.

use std::io::Write;
use std::path::Path;

use zip::CompressionMethod;
use zip::write::SimpleFileOptions;

use crate::backup::excluded;
use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ZipCount {
    pub files: u64,
    /// Bytes dos arquivos de origem (antes da compressão).
    pub bytes: u64,
}

/// Escreve o Zip de `root` (sem as exclusões) em `out`.
pub fn write_zip<W: Write>(root: &Path, excludes: &[String], out: W) -> Result<ZipCount> {
    let mut zw = zip::ZipWriter::new_stream(out);
    let opts = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .large_file(true);
    let mut count = ZipCount::default();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let mut entries: Vec<_> = std::fs::read_dir(&dir)
            .map_err(|e| Error::io(&dir, e))?
            .filter_map(std::result::Result::ok)
            .collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let path = entry.path();
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            if excluded(&rel, excludes) {
                continue;
            }
            let ft = entry.file_type().map_err(|e| Error::io(&path, e))?;
            if ft.is_symlink() {
                continue;
            }
            if ft.is_dir() {
                stack.push(path);
                continue;
            }
            zw.start_file(rel.as_str(), opts)
                .map_err(|e| zip_err(&path, e))?;
            let mut f = std::fs::File::open(&path).map_err(|e| Error::io(&path, e))?;
            let n = std::io::copy(&mut f, &mut zw).map_err(|e| Error::io(&path, e))?;
            count.files += 1;
            count.bytes += n;
        }
    }
    zw.finish().map_err(|e| zip_err(root, e))?;
    Ok(count)
}

fn zip_err(path: &Path, e: zip::result::ZipError) -> Error {
    Error::io(path, std::io::Error::other(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backup::DEFAULT_EXCLUDES;
    use crate::testutil::temp_dir;
    use std::io::Read;

    #[test]
    fn zip_sem_as_pastas_excluidas() {
        let d = temp_dir();
        let src = d.path().join("proj");
        for (p, c) in [
            ("Content/Mapa.umap", "mapa"),
            ("Saved/Logs/x.log", "log"),
            ("Plugins/P/Intermediate/z", "z"),
            (".git/lfs/objects/o", "o"),
            (".git/HEAD", "ref"),
            ("Jogo.uproject", "{}"),
        ] {
            let f = src.join(p);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, c).unwrap();
        }
        let mut buf = Vec::new();
        let ex: Vec<String> = DEFAULT_EXCLUDES.iter().map(|s| s.to_string()).collect();
        let n = write_zip(&src, &ex, &mut buf).unwrap();
        assert_eq!(n.files, 3);
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(buf)).unwrap();
        let mut names: Vec<String> = (0..z.len())
            .map(|i| z.by_index(i).unwrap().name().unwrap().to_string())
            .collect();
        names.sort();
        assert_eq!(names, [".git/HEAD", "Content/Mapa.umap", "Jogo.uproject"]);
        let mut s = String::new();
        z.by_name("Content/Mapa.umap")
            .unwrap()
            .read_to_string(&mut s)
            .unwrap();
        assert_eq!(s, "mapa");
    }
}
