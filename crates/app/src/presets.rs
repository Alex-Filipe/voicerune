//! Presets: combinações nomeadas de cancelamento, modo, ganho, mic e saída, para trocar de uso com um
//! clique (ex.: "Reunião", "Jogo"). Baixa latência, tema e janela ficam fora (são do app, não do uso).
//! Ficam no `config.ini`, uma seção `[preset Nome]` cada (ver `salvo`). Não há "preset ativo"
//! guardado: a tela marca o que bate com os ajustes atuais.

use crate::controlador::{Ajustes, Modo};

/// Nomes maiores são cortados (cabem na linha da janela e do flyout).
pub const NOME_MAX: usize = 40;

#[derive(Clone, Debug, PartialEq)]
pub struct Preset {
    pub nome: String,
    pub ia: bool,
    pub modo: Modo,
    pub ganho_db: f32,
    /// Parte do nome do microfone; `None` = o padrão do sistema.
    pub entrada: Option<String>,
    /// Parte do nome da saída; `None` = a padrão do sistema.
    pub saida: Option<String>,
}

impl Preset {
    /// Preset com os valores de `a`.
    pub fn de(nome: String, a: &Ajustes) -> Self {
        Self {
            nome,
            ia: a.ia,
            modo: a.modo,
            ganho_db: a.ganho_db,
            entrada: a.entrada.clone(),
            saida: a.saida.clone(),
        }
    }

    /// Põe os valores do preset em `a` (o resto dos ajustes não muda).
    pub fn aplicar(&self, a: &mut Ajustes) {
        a.ia = self.ia;
        a.modo = self.modo;
        a.ganho_db = self.ganho_db;
        a.entrada = self.entrada.clone();
        a.saida = self.saida.clone();
    }

    /// Os ajustes `a` estão com os valores deste preset?
    pub fn bate(&self, a: &Ajustes) -> bool {
        self.ia == a.ia
            && self.modo == a.modo
            && self.ganho_db == a.ganho_db
            && self.entrada == a.entrada
            && self.saida == a.saida
    }
}

/// Nome limpo (sem espaços nas pontas nem quebras de linha, até `NOME_MAX` letras); `None` se vazio.
pub fn limpar_nome(nome: &str) -> Option<String> {
    let n: String = nome.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let n: String = n.trim().chars().take(NOME_MAX).collect();
    let n = n.trim_end();
    (!n.is_empty()).then(|| n.to_string())
}

/// Posição do preset com este nome (sem diferenciar maiúsculas).
pub fn indice(lista: &[Preset], nome: &str) -> Option<usize> {
    let nome = limpar_nome(nome)?.to_lowercase();
    lista.iter().position(|p| p.nome.to_lowercase() == nome)
}

/// O primeiro preset que bate com os ajustes.
pub fn que_bate(lista: &[Preset], a: &Ajustes) -> Option<usize> {
    lista.iter().position(|p| p.bate(a))
}

/// Guarda os ajustes com este nome: um nome que já existe tem os valores trocados (no mesmo lugar);
/// um novo vai para o fim. Devolve a posição, ou `None` com nome vazio.
pub fn salvar(lista: &mut Vec<Preset>, nome: &str, a: &Ajustes) -> Option<usize> {
    let nome = limpar_nome(nome)?;
    match indice(lista, &nome) {
        Some(i) => {
            lista[i] = Preset::de(nome, a);
            Some(i)
        }
        None => {
            lista.push(Preset::de(nome, a));
            Some(lista.len() - 1)
        }
    }
}

/// Troca o nome do preset `i`. Recusa nome vazio ou de outro preset (mudar só maiúsculas pode).
pub fn renomear(lista: &mut [Preset], i: usize, nome: &str) -> bool {
    let Some(nome) = limpar_nome(nome) else { return false };
    if i >= lista.len() || indice(lista, &nome).is_some_and(|j| j != i) {
        return false;
    }
    lista[i].nome = nome;
    true
}

pub fn excluir(lista: &mut Vec<Preset>, i: usize) -> bool {
    if i >= lista.len() {
        return false;
    }
    lista.remove(i);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ajustes(modo: Modo, ganho_db: f32, entrada: Option<&str>) -> Ajustes {
        Ajustes { modo, ganho_db, entrada: entrada.map(Into::into), ..Ajustes::default() }
    }

    #[test]
    fn nome_limpo() {
        assert_eq!(limpar_nome("  Reunião \n"), Some("Reunião".into()));
        assert_eq!(limpar_nome("a\nb"), Some("a b".into()));
        assert_eq!(limpar_nome(" \t "), None);
        assert_eq!(limpar_nome(&"x".repeat(60)).map(|n| n.chars().count()), Some(NOME_MAX));
    }

    #[test]
    fn salvar_novo_e_substituir() {
        let mut l = Vec::new();
        let forte = ajustes(Modo::Forte, 5.0, Some("Fifine"));
        assert_eq!(salvar(&mut l, "Reunião", &forte), Some(0));
        assert_eq!(salvar(&mut l, "Jogo", &Ajustes::default()), Some(1));
        assert_eq!(salvar(&mut l, "  ", &forte), None);
        // Mesmo nome (outras maiúsculas): troca os valores no mesmo lugar e fica com o nome novo.
        let leve = ajustes(Modo::Leve, -2.0, None);
        assert_eq!(salvar(&mut l, "jogo", &leve), Some(1));
        assert_eq!(l.len(), 2);
        assert_eq!(l[1], Preset::de("jogo".into(), &leve));
    }

    #[test]
    fn aplicar_e_bater() {
        let p = Preset::de("Reunião".into(), &ajustes(Modo::Forte, 5.0, Some("Fifine")));
        // Baixa latência não faz parte do preset: fica como estava.
        let mut a = Ajustes { baixa_latencia: true, ..Ajustes::default() };
        assert!(!p.bate(&a));
        p.aplicar(&mut a);
        assert!(p.bate(&a) && a.baixa_latencia);
        assert_eq!((a.modo, a.ganho_db, a.entrada.as_deref()), (Modo::Forte, 5.0, Some("Fifine")));
        let l = vec![Preset::de("Outro".into(), &Ajustes::default()), p];
        assert_eq!(que_bate(&l, &a), Some(1));
        a.ganho_db = 6.0;
        assert_eq!(que_bate(&l, &a), None);
    }

    #[test]
    fn renomear_e_excluir() {
        let mut l = Vec::new();
        salvar(&mut l, "A", &Ajustes::default());
        salvar(&mut l, "B", &ajustes(Modo::Forte, 0.0, None));
        assert!(!renomear(&mut l, 0, "b"), "nome de outro preset");
        assert!(!renomear(&mut l, 0, ""));
        assert!(!renomear(&mut l, 5, "C"));
        assert!(renomear(&mut l, 0, "a"), "só maiúsculas");
        assert!(renomear(&mut l, 0, "Casa"));
        assert_eq!(l[0].nome, "Casa");
        assert!(!excluir(&mut l, 2));
        assert!(excluir(&mut l, 0));
        assert_eq!(l.iter().map(|p| p.nome.as_str()).collect::<Vec<_>>(), ["B"]);
    }
}
