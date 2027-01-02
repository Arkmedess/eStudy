//! Escolhas de Ajustes e o que elas pedem ao app.

use estudy_domain::{DspTrack, PomodoroPreset};
use estudy_ui_kit::{ClockFace, FontScale, PetCoat, ThemeMode, ThemePreset};

use crate::shared::day_view::DayView;
use estudy_ui_kit::PetMessage;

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
    /// Agentes de IA.
    Agents,
    /// Cópias, exportação, senha e versão.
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

/// Um agente de IA instalado neste computador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgentApp {
    /// Nome curto, usado no pedido de ligação.
    pub id: &'static str,
    /// Nome exibido.
    pub name: &'static str,
    /// Já usa o eStudy.
    pub connected: bool,
}

/// Agentes de IA ligados ao app pelo MCP.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AgentSettings {
    /// A pessoa liberou criar e mudar itens.
    pub may_write: bool,
    /// Agentes encontrados.
    pub found: Vec<AgentApp>,
    /// Nomes dos conhecidos que não estão aqui.
    pub missing: Vec<&'static str>,
    /// Últimos pedidos, do mais novo para o mais antigo.
    pub log: Vec<AgentEntry>,
}

/// Em que pé está a procura por versão nova.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum UpdateStage {
    /// Ainda não procurou.
    #[default]
    Idle,
    /// Procurando.
    Checking,
    /// Esta é a mais nova.
    Latest,
    /// Há uma versão nova.
    Found,
    /// Baixando e trocando.
    Installing,
    /// Trocada: falta reabrir.
    Installed,
    /// Não deu certo; o texto explica.
    Failed(String),
}

/// Versão do app e a procura por uma nova.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionState {
    /// Procurar ao abrir.
    pub check: bool,
    /// Versão nova encontrada, sem o `v`.
    pub newer: Option<String>,
    /// Esta cópia do app consegue se atualizar sozinha.
    pub can_install: bool,
    /// Andamento.
    pub stage: UpdateStage,
}

impl Default for VersionState {
    fn default() -> Self {
        Self {
            check: true,
            newer: None,
            can_install: false,
            stage: UpdateStage::Idle,
        }
    }
}

impl VersionState {
    /// Aviso curto para a barra do topo.
    #[must_use]
    pub fn notice(&self) -> Option<String> {
        let newer = self.newer.as_ref()?;
        Some(match self.stage {
            UpdateStage::Installed => "Reabra para atualizar".to_string(),
            UpdateStage::Installing => "Atualizando…".to_string(),
            _ => format!("Nova versão {newer}"),
        })
    }
}

/// Em que pé está o vínculo com a nuvem.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum CloudStage {
    /// Sem vínculo.
    #[default]
    Off,
    /// A pessoa está escolhendo a conta no navegador.
    Waiting,
    /// A conta tem dados de um aparelho com o eStudy antigo, que ainda não publicou a chave.
    NeedsCode,
    /// Trocando dados.
    Working,
    /// Em dia; o texto diz desde quando.
    On(String),
    /// Não deu certo; o texto explica.
    Failed(String),
}

/// Vínculo com o celular pela nuvem.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CloudState {
    /// Este programa tem cadastro no Google; sem ele, o cartão não aparece.
    pub available: bool,
    /// Já vinculado, mesmo que a última troca tenha falhado.
    pub linked: bool,
    /// Andamento.
    pub stage: CloudStage,
    /// Chave à mostra.
    pub code: Option<String>,
    /// Chave em digitação.
    pub code_draft: String,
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
    /// Gravar uma pasta de planilhas e notas em Documentos.
    ExportSheets,
    /// Abrir a pasta das cópias.
    OpenFolder,
    /// Procurar os agentes instalados.
    FindAgents,
    /// Ligar ou desligar um agente.
    LinkAgent {
        /// Nome curto do agente.
        id: &'static str,
        /// `true` liga.
        on: bool,
    },
    /// Pôr na área de transferência a configuração para outro agente.
    CopyAgentConfig,
    /// Procurar uma versão nova.
    CheckVersion,
    /// Baixar e instalar a versão nova.
    InstallVersion,
    /// Abrir a página da versão nova no navegador.
    OpenVersionPage,
    /// Fechar e abrir na versão instalada.
    Reopen,
    /// Entrar na conta Google.
    CloudConnect,
    /// Abrir os dados da nuvem com a chave digitada.
    CloudUseCode,
    /// Trocar dados agora.
    CloudSync,
    /// Repetir o que falhou: entrar ou trocar dados.
    CloudRetry,
    /// Mostrar ou esconder a chave.
    CloudShowCode,
    /// Desfazer o vínculo.
    CloudLeave,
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
    /// Procurar versão nova ao abrir.
    SetVersionCheck(bool),
    /// Mostra a versão nova em `Seus dados`.
    SeeVersion,
    /// Chave de recuperação em digitação.
    CloudCodeTyped(String),
    /// Cadastrar uma senha.
    CreatePassword,
    /// Trocar a senha.
    ChangePassword,
    /// Ficar sem senha.
    RemovePassword,
    /// Esconde ou mostra moedas e Loja.
    SetShopHidden(bool),
    /// Tela de abertura.
    SetStartIn(StartIn),
    /// Trecho do `Seu dia` mostrado ao entrar na Início.
    SetDayView(DayView),
    /// Fundo do topo da Início, pela posição na lista.
    PickWallpaper(usize),
    /// Mostra ou oculta um bloco da Início, pela posição na lista.
    ToggleHomeBlock(usize),
    /// Desloca uma coluna da Início, pela posição atual (`-1` esquerda, `1` direita).
    MoveHomeColumn(usize, i8),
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
    /// Trecho do `Seu dia` mostrado ao entrar na Início.
    pub day_view: DayView,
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
    /// Celular e nuvem.
    pub cloud: CloudState,
    /// Versão do app.
    pub version: VersionState,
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
            day_view: DayView::default(),
            focus_preset: PomodoroPreset::Classic25_5,
            auto_backup: AutoBackup::default(),
            folder: String::new(),
            copies: Vec::new(),
            agents: AgentSettings::default(),
            cloud: CloudState::default(),
            version: VersionState::default(),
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
