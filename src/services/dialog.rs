use std::path::PathBuf;

pub fn pick_open_file(title: &str, filter_name: &str, extensions: &[&str]) -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::UI::Controls::Dialogs::{
            GetOpenFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST,
            OPENFILENAMEW,
        };
        use windows::core::{PCWSTR, PWSTR};

        let mut buffer = vec![0u16; 1024];
        let title_wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        let filter_wide = build_filter(filter_name, extensions);

        let mut options = OPENFILENAMEW {
            lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
            lpstrFile: PWSTR(buffer.as_mut_ptr()),
            nMaxFile: buffer.len() as u32,
            lpstrTitle: PCWSTR(title_wide.as_ptr()),
            lpstrFilter: PCWSTR(filter_wide.as_ptr()),
            nFilterIndex: 1,
            Flags: OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
            ..Default::default()
        };

        if !unsafe { GetOpenFileNameW(&mut options) }.as_bool() {
            return None;
        }
        extract_path(&buffer)
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = (title, filter_name, extensions);
        None
    }
}

pub fn pick_save_file(
    title: &str,
    default_name: &str,
    filter_name: &str,
    extensions: &[&str],
    default_ext: &str,
) -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::UI::Controls::Dialogs::{
            GetSaveFileNameW, OFN_EXPLORER, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST,
            OPENFILENAMEW,
        };
        use windows::core::{PCWSTR, PWSTR};

        let mut buffer = vec![0u16; 1024];
        for (idx, code) in default_name.encode_utf16().take(1023).enumerate() {
            buffer[idx] = code;
        }
        let title_wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        let def_ext_wide: Vec<u16> = default_ext.encode_utf16().chain(std::iter::once(0)).collect();
        let filter_wide = build_filter(filter_name, extensions);

        let mut options = OPENFILENAMEW {
            lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
            lpstrFile: PWSTR(buffer.as_mut_ptr()),
            nMaxFile: buffer.len() as u32,
            lpstrTitle: PCWSTR(title_wide.as_ptr()),
            lpstrFilter: PCWSTR(filter_wide.as_ptr()),
            lpstrDefExt: PCWSTR(def_ext_wide.as_ptr()),
            nFilterIndex: 1,
            Flags: OFN_EXPLORER | OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
            ..Default::default()
        };

        if !unsafe { GetSaveFileNameW(&mut options) }.as_bool() {
            return None;
        }
        extract_path(&buffer)
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = (title, default_name, filter_name, extensions, default_ext);
        None
    }
}

pub fn pick_folder(title: &str) -> Result<Option<PathBuf>, String> {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::{System::Com::*, UI::Shell::*};
        use windows::core::PCWSTR;
        unsafe {
            let initialized = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
            let result = (|| -> windows::core::Result<PathBuf> {
                let dialog: IFileOpenDialog =
                    CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
                dialog.SetOptions(
                    FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST | FOS_NOCHANGEDIR,
                )?;
                let title_w: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
                dialog.SetTitle(PCWSTR(title_w.as_ptr()))?;
                dialog.Show(None)?;
                let item = dialog.GetResult()?;
                let path = item.GetDisplayName(SIGDN_FILESYSPATH)?;
                let text = path.to_string();
                CoTaskMemFree(Some(path.0.cast()));
                Ok(PathBuf::from(text?))
            })();
            if initialized {
                CoUninitialize();
            }
            match result {
                Ok(path) => Ok(Some(path)),
                Err(error)
                    if error.code()
                        == windows::core::HRESULT::from_win32(
                            windows::Win32::Foundation::ERROR_CANCELLED.0,
                        ) =>
                {
                    Ok(None)
                }
                Err(error) => Err(format!("No se pudo abrir el selector de carpetas: {error}")),
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = title;
        Ok(None)
    }
}

pub fn open_external_url(url: &str) {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        use windows::core::{PCWSTR, w};
        let url_wide: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            ShellExecuteW(
                None,
                w!("open"),
                PCWSTR(url_wide.as_ptr()),
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            );
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

#[cfg(target_os = "windows")]
fn build_filter(name: &str, extensions: &[&str]) -> Vec<u16> {
    let mut text = String::new();
    text.push_str(name);
    text.push('\0');
    for (idx, ext) in extensions.iter().enumerate() {
        if idx > 0 {
            text.push(';');
        }
        text.push_str(&format!("*.{ext}"));
    }
    text.push('\0');
    text.push_str("Todos los archivos\0*.*\0\0");
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(target_os = "windows")]
fn extract_path(buffer: &[u16]) -> Option<PathBuf> {
    let raw: Vec<u16> = buffer.iter().take_while(|c| **c != 0).copied().collect();
    if raw.is_empty() {
        None
    } else {
        Some(PathBuf::from(String::from_utf16_lossy(&raw)))
    }
}
