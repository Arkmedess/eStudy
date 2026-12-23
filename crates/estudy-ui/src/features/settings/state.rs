//! Escolhas de Ajustes e o que elas pedem ao app.

use estudy_domain::{DspTrack, PomodoroPreset};
use estudy_ui_kit::{ClockFace, FontScale, PetCoat, ThemeMode, ThemePreset};

use super::pet::PetMessage;

/// Abas da tela.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SettingsTab {
    /// Tema, letra, Início e movimento.
    #[default]
    Appearance,
    /// O pet, as roupas dele e onde aparece.
    Pet,
    /// Nome, foco, metas e a semana.
    Day,
    /// Cópias, exportação e agentes.
    Data,
    /// Teclado e mouse.
    Shortcuts,
}

/// Claro, escuro ou conforme a hora.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ModeChoice {
    /// Sempre claro.
    #[default]
    Light,
    /// Sempre escuro.
    Dark,
    /// Escuro das 18h às 6h.
    Auto,
}

impl ModeChoice {
    /// Todas as opções, na ordem exibida.
    pub const ALL: [(Self, &'static str); 3] = [
        (Self::Light, "Claro"),
        (Self::Dark, "Escuro"),
        (Self::Auto, "Automático"),
    ];

    /// Modo que vale na hora informada (`0..24`).
    #[must_use]
    pub const fn at(self, hour: u32) -> ThemeMode {
        match self {
            Self::Light => ThemeMode::Light,
            Self::Auto if hour >= 6 && hour < 18 => ThemeMode::Light,
            Self::Dark | Self::Auto => ThemeMode::Dark,
        }
    }

    /// Escolha fixa correspondente a um modo.
    #[must_use]
    pub const fn fixed(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self::Light,
            ThemeMode::Dark => Self::Dark,
        }
    }
}

/// Tela mostrada ao abrir o app.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum StartIn {
    /// Sempre a Início.
    #[default]
    Home,
    /// A tela em que a pessoa parou.
    LastScreen,
}

/// De quanto em quanto tempo o app se copia ao abrir.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AutoBackup {
    /// Só quando a pessoa pede.
    Never,
    /// Uma por dia.
    #[default]
    Daily,
    /// Uma por semana.
    Weekly,
}

impl AutoBackup {
    /// Intervalo em dias; `None` desliga.
    #[must_use]
    pub const fn days(self) -> Option<i64> {
        match self {
            Self::Never => None,
            Self::Daily => Some(1),
            Self::Weekly => Some(7),
        }
    }
}

/// Uma cópia de segurança, já em palavras.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyEntry {
    /// Caminho do arquivo.
    pub path: String,
    /// `Hoje, 09:12`.
    pub when: String,
    /// `automática · 500 KB`.
    pub detail: String,
}

/// Um pedido de gravação feito por um agente, já em palavras.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentEntry {
    /// `Nova tarefa: Ler capítulo 3`.
    pub what: String,
    /// `Feito · Hoje, 09:12`.
    pub detail: String,
}

/// Agentes de IA ligados ao app pelo MCP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentSettings {
    /// A pessoa liberou criar e mudar itens.
    pub may_write: bool,
    /// Comando que liga um agente ao app.
    pub command: String,
    /// Últimos pedidos, do mais novo para o mais antigo.
    pub log: Vec<AgentEntry>,
}

impl Default for AgentSettings {
    fn default() -> Self {
        Self {
            may_write: false,
            command: "claude mcp add --scope user estudy -- estudy-mcp".to_string(),
            log: Vec::new(),
        }
    }
}

/// O que só o app hospedeiro sabe fazer com os arquivos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataRequest {
    /// Copiar o banco agora.
    CopyNow,
    /// Voltar para a cópia deste caminho.
    Restore(String),
    /// Gravar um arquivo único em Documentos.
    Export,
    /// Abrir a pasta das cópias.
    OpenFolder,
    /// Pôr na área de transferência o comando que liga um agente.
    CopyAgentCommand,
}

/// Mensagens da tela de Ajustes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsMessage {
    /// Troca de aba.
    SetTab(SettingsTab),
    /// Seleciona um tema.
    SelectThemePreset(ThemePreset),
    /// Mostrador do foco; `None` acompanha o tema.
    SetClock(Option<ClockFace>),
    /// Escolha da aba do pet.
    Pet(PetMessage),
    /// Mostra na Loja um pet que ainda não é da pessoa.
    SeeInShop(PetCoat),
    /// Claro, escuro ou automático.
    SetMode(ModeChoice),
    /// Tamanho da letra.
    SetFontScale(FontScale),
    /// Liga ou desliga as animações.
    SetAnimations(bool),
    /// Liga ou desliga a textura do fundo.
    SetTexture(bool),
    /// Liga ou desliga a busca de capas de livros.
    SetBookCovers(bool),
    /// Libera ou proíbe as gravações de agentes.
    SetAgentWrites(bool),
    /// Esconde ou mostra moedas e Loja.
    SetShopHidden(bool),
    /// Tela de abertura.
    SetStartIn(StartIn),
    /// Fundo do topo da Início, pela posição na lista.
    PickWallpaper(usize),
    /// Mostra ou oculta um bloco da Início, pela posição na lista.
    ToggleHomeBlock(usize),
    /// Nome digitado; vale na hora.
    NameChanged(String),
    /// Cidade em digitação.
    CityChanged(String),
    /// Busca o clima da cidade digitada.
    SubmitCity,
    /// Duração com que o foco começa.
    SetFocusPreset(PomodoroPreset),
    /// Som do foco.
    SetTrack(DspTrack),
    /// Volume do som (`0..=100`).
    SetVolume(u8),
    /// Soma à meta de blocos por dia.
    StepCycles(i8),
    /// Soma à meta semanal de estudo.
    StepStudyHours(i8),
    /// Soma à meta de livros do ano.
    StepBooks(i8),
    /// Abre `Minha rotina` em Tarefas.
    EditRoutine,
    /// Frequência das cópias automáticas.
    SetAutoBackup(AutoBackup),
    /// Pede confirmação para restaurar a cópia desta posição.
    AskRestore(usize),
    /// Desiste de restaurar.
    CancelRestore,
    /// Restaura a cópia escolhida.
    ConfirmRestore,
    /// Pedido que mexe em arquivos ou na área de transferência.
    Data(DataRequest),
}

/// Estado próprio de Ajustes; o resto das escolhas mora nos módulos de origem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsState {
    /// Aba aberta.
    pub tab: SettingsTab,
    /// Claro, escuro ou automático.
    pub mode: ModeChoice,
    /// Entradas de tela e paisagem em movimento.
    pub animations: bool,
    /// Folhas claras atrás dos cartões.
    pub texture: bool,
    /// Procurar capas de livros na internet.
    pub book_covers: bool,
    /// Tela de abertura.
    pub start_in: StartIn,
    /// Duração com que o foco começa.
    pub focus_preset: PomodoroPreset,
    /// Frequência das cópias automáticas.
    pub auto_backup: AutoBackup,
    /// Pasta dos dados.
    pub folder: String,
    /// Cópias existentes, da mais nova para a mais antiga.
    pub copies: Vec<CopyEntry>,
    /// Agentes de IA.
    pub agents: AgentSettings,
    /// Cópia à espera de confirmação.
    pub restoring: Option<usize>,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            tab: SettingsTab::default(),
            mode: ModeChoice::default(),
            animations: true,
            texture: true,
            book_covers: true,
            start_in: StartIn::default(),
            focus_preset: PomodoroPreset::Classic25_5,
            auto_backup: AutoBackup::default(),
            folder: String::new(),
            copies: Vec::new(),
            agents: AgentSettings::default(),
            restoring: None,
        }
    }
}

impl SettingsState {
    /// Cópia à espera de confirmação.
    #[must_use]
    pub fn restoring_copy(&self) -> Option<&CopyEntry> {
        self.copies.get(self.restoring?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automatic_mode_is_dark_only_at_night() {
        for (hour, mode) in [
            (0, ThemeMode::Dark),
            (5, ThemeMode::Dark),
            (6, ThemeMode::Light),
            (17, ThemeMode::Light),
            (18, ThemeMode::Dark),
        ] {
            assert_eq!(ModeChoice::Auto.at(hour), mode, "{hour}h");
        }
        assert_eq!(ModeChoice::Light.at(23), ThemeMode::Light);
        assert_eq!(ModeChoice::Dark.at(12), ThemeMode::Dark);
    }
}
