//! Clima exibido na Início. A busca fica no shell desktop; aqui só os dados e rótulos.

/// Leitura atual e próximas horas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeatherSnapshot {
    /// Temperatura atual em graus Celsius.
    pub temp_c: i16,
    /// Código WMO retornado pelo Open-Meteo.
    pub code: u8,
    /// Até três pares `(hora local, temperatura)`.
    pub hours: Vec<(u8, i16)>,
}

impl WeatherSnapshot {
    /// Descrição curta do código WMO.
    #[must_use]
    pub const fn label(&self) -> &'static str {
        match self.code {
            0 => "Céu limpo",
            1 | 2 => "Parcialmente nublado",
            3 => "Nublado",
            45 | 48 => "Neblina",
            51..=67 | 80..=82 => "Chuva",
            71..=77 | 85 | 86 => "Neve",
            95..=99 => "Temporal",
            _ => "Tempo indefinido",
        }
    }
}
