//! Iniciar com o sistema. No Windows é o valor `VoiceRune` em
//! `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (sem administrador), com o caminho do exe
//! atual e `--bandeja` se for para abrir só o ícone. O registro é a fonte da verdade: a tela lê dele
//! ao abrir, e o Gerenciador de Tarefas pode desativar a entrada (`StartupApproved\Run`), o que conta
//! como desligado. Até 2026-10-30 o valor se chamava `mic-limpo` (ver `migrar`).
//!
//! No macOS é um LaunchAgent do usuário (`~/Library/LaunchAgents/io.github.alex-filipe.voicerune.plist`), com o
//! executável atual e `--bandeja` do mesmo jeito; o arquivo é a fonte da verdade (existe = ligado). Só vale a partir
//! do próximo login (não é carregado na hora). Desligado em Ajustes do Sistema → Itens de Início, o arquivo continua
//! lá e a chave segue ligada: o app não lê esse estado.

use std::io;
use std::path::Path;

/// Argumento da linha registrada: abrir sem a janela, só com o ícone na bandeja.
pub const ARG_BANDEJA: &str = "--bandeja";

/// Existe "iniciar com o sistema" nesta plataforma?
pub const DISPONIVEL: bool = cfg!(any(windows, target_os = "macos"));

/// Linha de comando registrada: o exe entre aspas (o caminho pode ter espaços) e o argumento.
pub fn linha(exe: &Path, bandeja: bool) -> String {
    let arg = if bandeja { format!(" {ARG_BANDEJA}") } else { String::new() };
    format!("\"{}\"{arg}", exe.display())
}

/// A linha registrada abre só na bandeja? (Olha só os argumentos depois do exe.)
pub fn so_bandeja(linha: &str) -> bool {
    let args = match linha.trim_start().strip_prefix('"') {
        Some(resto) => resto.split_once('"').map_or("", |(_, a)| a),
        None => linha.split_once(' ').map_or("", |(_, a)| a),
    };
    args.split_whitespace().any(|a| a == ARG_BANDEJA)
}

/// O app abre com o sistema? `Some(só na bandeja)` se sim.
#[cfg(windows)]
pub fn ler() -> Option<bool> {
    let linha = registro::ler_texto(registro::RUN, registro::NOME)?;
    // Desativado pelo Gerenciador de Tarefas: 1º byte ímpar (02 = ativo, 03 = desativado).
    let aprovado = registro::ler_binario(registro::APROVADO, registro::NOME);
    if aprovado.is_some_and(|b| b.first().is_some_and(|b| b & 1 == 1)) {
        return None;
    }
    Some(so_bandeja(&linha))
}

/// Liga (com o exe atual) ou desliga. Ligar também tira a desativação do Gerenciador de Tarefas.
#[cfg(windows)]
pub fn gravar(ligado: bool, bandeja: bool) -> io::Result<()> {
    registro::apagar(registro::APROVADO, registro::NOME)?;
    if !ligado {
        return registro::apagar(registro::RUN, registro::NOME);
    }
    registro::gravar_texto(registro::RUN, registro::NOME, &linha(&std::env::current_exe()?, bandeja))
}

/// Troca o valor de antes do nome VoiceRune (`mic-limpo`) pelo atual, com o exe atual (o antigo
/// aponta para `voicerune.exe`), o mesmo `--bandeja` e a mesma desativação do Gerenciador de
/// Tarefas, e apaga o antigo: sem isso o "iniciar com o sistema" se perderia ou abriria duas cópias.
/// Se o atual já existe, ele vale e o antigo só é apagado.
#[cfg(windows)]
pub fn migrar() -> io::Result<()> {
    use registro::{ANTIGO, APROVADO, NOME, RUN};
    let Some(antiga) = registro::ler_texto(RUN, ANTIGO) else {
        return Ok(());
    };
    if registro::ler_texto(RUN, NOME).is_none() {
        let aprovado = registro::ler_binario(APROVADO, ANTIGO);
        registro::apagar(APROVADO, NOME)?;
        registro::gravar_texto(RUN, NOME, &linha(&std::env::current_exe()?, so_bandeja(&antiga)))?;
        if let Some(b) = aprovado {
            registro::gravar_binario(APROVADO, NOME, &b)?;
        }
    }
    registro::apagar(APROVADO, ANTIGO)?;
    registro::apagar(RUN, ANTIGO)
}

#[cfg(target_os = "macos")]
pub fn ler() -> Option<bool> {
    agente::ler()
}

#[cfg(target_os = "macos")]
pub fn gravar(ligado: bool, bandeja: bool) -> io::Result<()> {
    agente::gravar(ligado, bandeja)
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn ler() -> Option<bool> {
    None
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn gravar(_ligado: bool, _bandeja: bool) -> io::Result<()> {
    Err(io::Error::from(io::ErrorKind::Unsupported))
}

/// Fora do Windows não houve nome antigo.
#[cfg(not(windows))]
pub fn migrar() -> io::Result<()> {
    Ok(())
}

/// Plist do LaunchAgent, em texto (sem crate de plist). `RunAtLoad` abre no login; `LimitLoadToSessionType`
/// = Aqua só na sessão com tela; `ProcessType` = Interactive para o sistema não frear o áudio.
pub fn plist(exe: &Path, bandeja: bool) -> String {
    let xml = |t: &str| t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let arg = if bandeja { format!("\n        <string>{ARG_BANDEJA}</string>") } else { String::new() };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{ROTULO}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{exe}</string>{arg}
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>LimitLoadToSessionType</key>
    <string>Aqua</string>
    <key>ProcessType</key>
    <string>Interactive</string>
</dict>
</plist>
"#,
        exe = xml(&exe.display().to_string()),
    )
}

/// Rótulo do LaunchAgent (= id do `.app`).
pub const ROTULO: &str = "io.github.alex-filipe.voicerune";

/// O plist gravado abre só na bandeja?
pub fn plist_so_bandeja(texto: &str) -> bool {
    texto.contains(&format!("<string>{ARG_BANDEJA}</string>"))
}

#[cfg(target_os = "macos")]
mod agente {
    use std::io;
    use std::path::{Path, PathBuf};

    fn caminho() -> Option<PathBuf> {
        let home = std::env::var_os("HOME")?;
        Some(PathBuf::from(home).join("Library/LaunchAgents").join(format!("{}.plist", super::ROTULO)))
    }

    pub fn ler() -> Option<bool> {
        ler_de(&caminho()?)
    }

    pub fn gravar(ligado: bool, bandeja: bool) -> io::Result<()> {
        let c = caminho().ok_or_else(|| io::Error::other("HOME não definido"))?;
        gravar_em(&c, &std::env::current_exe()?, ligado, bandeja)
    }

    pub(super) fn ler_de(c: &Path) -> Option<bool> {
        std::fs::read_to_string(c).ok().map(|t| super::plist_so_bandeja(&t))
    }

    /// Grava num temporário e troca (nunca um plist pela metade); desligar apaga o arquivo.
    pub(super) fn gravar_em(c: &Path, exe: &Path, ligado: bool, bandeja: bool) -> io::Result<()> {
        if !ligado {
            return match std::fs::remove_file(c) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
                _ => Ok(()),
            };
        }
        if let Some(pasta) = c.parent() {
            std::fs::create_dir_all(pasta)?;
        }
        let tmp = c.with_extension("plist.tmp");
        std::fs::write(&tmp, super::plist(exe, bandeja))?;
        std::fs::rename(&tmp, c)
    }
}

#[cfg(windows)]
mod registro {
    use std::io;

    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, WIN32_ERROR};
    use windows::Win32::System::Registry::{
        RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_BINARY, REG_ROUTINE_FLAGS, REG_SZ,
        RRF_RT_REG_BINARY, RRF_RT_REG_SZ,
    };

    pub const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    pub const APROVADO: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");
    pub const NOME: PCWSTR = w!("VoiceRune");
    /// O nome de antes (até 2026-10-30), só para `migrar`.
    pub const ANTIGO: PCWSTR = w!("mic-limpo");

    fn erro(e: WIN32_ERROR) -> io::Error {
        io::Error::from_raw_os_error(e.0 as i32)
    }

    /// Lê um valor em `HKCU\chave`; `None` se não existe ou não é do tipo pedido.
    fn ler(chave: PCWSTR, nome: PCWSTR, tipo: REG_ROUTINE_FLAGS) -> Option<Vec<u8>> {
        let mut tam = 0u32;
        // SAFETY: 1ª chamada só pergunta o tamanho; a 2ª escreve no máximo `tam` bytes no `buf`.
        unsafe {
            RegGetValueW(HKEY_CURRENT_USER, chave, nome, tipo, None, None, Some(&mut tam)).ok().ok()?;
            let mut buf = vec![0u8; tam as usize];
            RegGetValueW(HKEY_CURRENT_USER, chave, nome, tipo, None, Some(buf.as_mut_ptr().cast()), Some(&mut tam))
                .ok()
                .ok()?;
            buf.truncate(tam as usize);
            Some(buf)
        }
    }

    pub fn ler_texto(chave: PCWSTR, nome: PCWSTR) -> Option<String> {
        let b = ler(chave, nome, RRF_RT_REG_SZ)?;
        let u: Vec<u16> = b.as_chunks::<2>().0.iter().map(|&p| u16::from_le_bytes(p)).collect();
        Some(String::from_utf16_lossy(&u).trim_end_matches('\0').to_string())
    }

    pub fn ler_binario(chave: PCWSTR, nome: PCWSTR) -> Option<Vec<u8>> {
        ler(chave, nome, RRF_RT_REG_BINARY)
    }

    pub fn gravar_texto(chave: PCWSTR, nome: PCWSTR, texto: &str) -> io::Result<()> {
        let u: Vec<u16> = texto.encode_utf16().chain([0]).collect();
        // SAFETY: `u` vive até o fim da chamada e o tamanho em bytes inclui o 0 final.
        let r = unsafe {
            RegSetKeyValueW(HKEY_CURRENT_USER, chave, nome, REG_SZ.0, Some(u.as_ptr().cast()), (u.len() * 2) as u32)
        };
        r.ok().map_err(|_| erro(r))
    }

    pub fn gravar_binario(chave: PCWSTR, nome: PCWSTR, dados: &[u8]) -> io::Result<()> {
        let tam = dados.len() as u32;
        // SAFETY: `dados` vive até o fim da chamada e tem `tam` bytes.
        let r = unsafe {
            RegSetKeyValueW(HKEY_CURRENT_USER, chave, nome, REG_BINARY.0, Some(dados.as_ptr().cast()), tam)
        };
        r.ok().map_err(|_| erro(r))
    }

    /// Apaga o valor; não existir já é o resultado pedido.
    pub fn apagar(chave: PCWSTR, nome: PCWSTR) -> io::Result<()> {
        // SAFETY: só strings constantes.
        match unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, chave, nome) } {
            r if r.is_ok() || r == ERROR_FILE_NOT_FOUND => Ok(()),
            r => Err(erro(r)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linha_ida_e_volta() {
        let exe = Path::new(r"C:\Program Files\VoiceRune\voicerune.exe");
        assert_eq!(linha(exe, true), r#""C:\Program Files\VoiceRune\voicerune.exe" --bandeja"#);
        assert!(so_bandeja(&linha(exe, true)));
        assert!(!so_bandeja(&linha(exe, false)));
        // Um caminho com "--bandeja" no nome não conta; sem aspas também é lido.
        assert!(!so_bandeja(r#""C:\--bandeja\voicerune.exe""#));
        assert!(so_bandeja(r"C:\app\voicerune.exe --bandeja"));
        assert!(!so_bandeja(""));
    }

    #[test]
    fn plist_ida_e_volta() {
        let exe = Path::new("/Apps/R&D <1>/VoiceRune.app/Contents/MacOS/voicerune");
        let p = plist(exe, true);
        assert!(p.contains("<string>/Apps/R&amp;D &lt;1&gt;/VoiceRune.app/Contents/MacOS/voicerune</string>"));
        assert!(p.contains(&format!("<string>{ROTULO}</string>")));
        assert!(plist_so_bandeja(&p));
        assert!(!plist_so_bandeja(&plist(exe, false)));
        // Um caminho com "--bandeja" no nome não conta.
        assert!(!plist_so_bandeja(&plist(Path::new("/x/--bandeja/voicerune"), false)));
    }

    /// Liga, troca o "só na bandeja", desliga e desliga de novo, numa pasta temporária (não toca no
    /// `~/Library/LaunchAgents`). A pasta `LaunchAgents` é criada se faltar.
    #[cfg(target_os = "macos")]
    #[test]
    fn agente_liga_e_desliga() {
        let base = std::env::temp_dir().join(format!("voicerune-agente-{}", std::process::id()));
        let c = base.join("LaunchAgents").join(format!("{ROTULO}.plist"));
        let exe = Path::new("/Apps/VoiceRune.app/Contents/MacOS/voicerune");
        assert_eq!(agente::ler_de(&c), None);
        agente::gravar_em(&c, exe, true, true).unwrap();
        assert_eq!(agente::ler_de(&c), Some(true));
        agente::gravar_em(&c, exe, true, false).unwrap();
        assert_eq!(agente::ler_de(&c), Some(false));
        assert!(!c.with_extension("plist.tmp").exists());
        // O plist gravado é válido para o macOS.
        let lint = std::process::Command::new("plutil").arg("-lint").arg(&c).status().unwrap();
        assert!(lint.success());
        agente::gravar_em(&c, exe, false, false).unwrap();
        assert_eq!(agente::ler_de(&c), None);
        agente::gravar_em(&c, exe, false, false).unwrap();
        let _ = std::fs::remove_dir_all(&base);
    }
}
