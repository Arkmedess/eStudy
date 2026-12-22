//! Consulta de clima atual e previsão curta via Open-Meteo (sem chave de API).

use estudy_ui::WeatherSnapshot;
use serde_json::Value;
use std::process::Command;

const GEOCODING_URL: &str = "https://geocoding-api.open-meteo.com/v1/search";
const FORECAST_URL: &str = "https://api.open-meteo.com/v1/forecast";
const HOUR_OFFSETS: [usize; 3] = [2, 4, 6];

/// Consulta o clima atual e as próximas 3 marcações (+2h, +4h, +6h) para a cidade informada.
pub fn fetch_weather(city: &str) -> Result<WeatherSnapshot, String> {
    let city = validate_city(city)?;
    let geo_body = curl_get(
        GEOCODING_URL,
        &[
            ("name", city),
            ("count", "1"),
            ("language", "pt"),
            ("format", "json"),
        ],
    )?;
    let (lat, lon) = parse_coordinates(&geo_body)?;
    let lat_str = lat.to_string();
    let lon_str = lon.to_string();
    let forecast_body = curl_get(
        FORECAST_URL,
        &[
            ("latitude", &lat_str),
            ("longitude", &lon_str),
            ("current", "temperature_2m,weather_code"),
            ("hourly", "temperature_2m"),
            ("forecast_days", "2"),
            ("timezone", "auto"),
        ],
    )?;
    parse_forecast(&forecast_body)
}

fn validate_city(city: &str) -> Result<&str, String> {
    let trimmed = city.trim();
    if trimmed.is_empty() {
        return Err("Informe uma cidade.".to_string());
    }
    Ok(trimmed)
}

fn curl_get(url: &str, params: &[(&str, &str)]) -> Result<Vec<u8>, String> {
    let mut cmd = Command::new("curl");
    cmd.args(["--max-time", "8", "--fail", "--silent", "-G", url]);
    for (key, value) in params {
        cmd.arg("--data-urlencode").arg(format!("{key}={value}"));
    }
    let output = cmd
        .output()
        .map_err(|_| "Falha ao executar curl.".to_string())?;
    if !output.status.success() {
        return Err("Não foi possível consultar o clima.".to_string());
    }
    Ok(output.stdout)
}

fn parse_coordinates(body: &[u8]) -> Result<(f64, f64), String> {
    let payload: Value = serde_json::from_slice(body)
        .map_err(|_| "Resposta inválida de localização.".to_string())?;
    let first = payload
        .get("results")
        .and_then(Value::as_array)
        .and_then(|items| items.first())
        .ok_or_else(|| "Cidade não encontrada.".to_string())?;
    let lat = first
        .get("latitude")
        .and_then(Value::as_f64)
        .ok_or_else(|| "Latitude ausente na resposta.".to_string())?;
    let lon = first
        .get("longitude")
        .and_then(Value::as_f64)
        .ok_or_else(|| "Longitude ausente na resposta.".to_string())?;
    Ok((lat, lon))
}

fn parse_forecast(body: &[u8]) -> Result<WeatherSnapshot, String> {
    let payload: Value =
        serde_json::from_slice(body).map_err(|_| "Resposta inválida de previsão.".to_string())?;
    let current = payload
        .get("current")
        .ok_or_else(|| "Dados atuais ausentes na previsão.".to_string())?;
    let current_time = current
        .get("time")
        .and_then(Value::as_str)
        .ok_or_else(|| "Horário atual ausente.".to_string())?;
    let temp_c = current
        .get("temperature_2m")
        .and_then(Value::as_f64)
        .map(to_celsius)
        .ok_or_else(|| "Temperatura atual ausente.".to_string())?;
    let code_u64 = current
        .get("weather_code")
        .and_then(Value::as_u64)
        .ok_or_else(|| "Código de tempo ausente.".to_string())?;
    let code = u8::try_from(code_u64).unwrap_or(u8::MAX);

    let hours = extract_upcoming_hours(&payload, current_time);
    Ok(WeatherSnapshot {
        temp_c,
        code,
        hours,
    })
}

fn extract_upcoming_hours(payload: &Value, current_time: &str) -> Vec<(u8, i16)> {
    let Some(prefix) = current_time.get(..13) else {
        return Vec::new();
    };
    let Some(hourly) = payload.get("hourly") else {
        return Vec::new();
    };
    let Some(times) = hourly.get("time").and_then(Value::as_array) else {
        return Vec::new();
    };
    let Some(temps) = hourly.get("temperature_2m").and_then(Value::as_array) else {
        return Vec::new();
    };
    // Compara data+hora (YYYY-MM-DDTHH) para atravessar virada de dia sem parse de calendário.
    let Some(base_idx) = times
        .iter()
        .position(|t| t.as_str().is_some_and(|s| s.starts_with(prefix)))
    else {
        return Vec::new();
    };

    HOUR_OFFSETS
        .iter()
        .filter_map(|offset| {
            let idx = base_idx + offset;
            let hour = times.get(idx)?.as_str().and_then(extract_hour)?;
            let temp = to_celsius(temps.get(idx)?.as_f64()?);
            Some((hour, temp))
        })
        .collect()
}

/// Arredonda para graus inteiros; a conversão `as` satura nos limites de `i16`.
#[allow(clippy::cast_possible_truncation)]
fn to_celsius(value: f64) -> i16 {
    value.round() as i16
}

fn extract_hour(iso_time: &str) -> Option<u8> {
    iso_time.get(11..13)?.parse::<u8>().ok()
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "usa a internet; rode com `cargo test -p estudy-desktop -- --ignored`"]
    fn fetches_weather_from_the_real_service() {
        let snapshot = fetch_weather("Recife").expect("consulta ao Open-Meteo");
        assert_eq!(snapshot.hours.len(), HOUR_OFFSETS.len());
    }

    #[test]
    fn rejects_empty_city_without_network() {
        assert!(validate_city("").is_err());
        assert!(validate_city("   ").is_err());
        assert!(fetch_weather("   ").is_err());
    }

    #[test]
    fn parses_coordinates_from_geocoding_response() {
        let json = br#"{
            "results": [
                { "name": "Curitiba", "latitude": -25.4284, "longitude": -49.2733 }
            ]
        }"#;
        let (lat, lon) = parse_coordinates(json).expect("coordenadas válidas");
        assert!((lat - (-25.4284)).abs() < 1e-6);
        assert!((lon - (-49.2733)).abs() < 1e-6);
    }

    #[test]
    fn returns_error_when_city_is_not_found() {
        let empty_results = br#"{ "results": [] }"#;
        let missing_results = br#"{ "generationtime_ms": 0.4 }"#;
        assert!(parse_coordinates(empty_results).is_err());
        assert!(parse_coordinates(missing_results).is_err());
    }

    #[test]
    fn parses_forecast_with_plus_2_4_6_hours() {
        let json = br#"{
            "current": {
                "time": "2026-04-12T10:15",
                "temperature_2m": 22.6,
                "weather_code": 2
            },
            "hourly": {
                "time": [
                    "2026-04-12T09:00",
                    "2026-04-12T10:00",
                    "2026-04-12T11:00",
                    "2026-04-12T12:00",
                    "2026-04-12T13:00",
                    "2026-04-12T14:00",
                    "2026-04-12T15:00",
                    "2026-04-12T16:00"
                ],
                "temperature_2m": [19.0, 22.4, 23.1, 24.6, 25.0, 25.4, 24.8, 23.2]
            }
        }"#;
        let snapshot = parse_forecast(json).expect("previsão válida");
        assert_eq!(snapshot.temp_c, 23);
        assert_eq!(snapshot.code, 2);
        assert_eq!(snapshot.hours, vec![(12, 25), (14, 25), (16, 23)]);
    }

    #[test]
    fn handles_day_rollover_in_hourly_forecast() {
        let json = br#"{
            "current": {
                "time": "2026-04-12T22:30",
                "temperature_2m": 18.2,
                "weather_code": 61
            },
            "hourly": {
                "time": [
                    "2026-04-12T22:00",
                    "2026-04-12T23:00",
                    "2026-04-13T00:00",
                    "2026-04-13T01:00",
                    "2026-04-13T02:00",
                    "2026-04-13T03:00",
                    "2026-04-13T04:00"
                ],
                "temperature_2m": [18.0, 17.5, 16.6, 16.0, 15.4, 15.0, 14.7]
            }
        }"#;
        let snapshot = parse_forecast(json).expect("previsão na virada de dia");
        assert_eq!(snapshot.temp_c, 18);
        assert_eq!(snapshot.code, 61);
        assert_eq!(snapshot.hours, vec![(0, 17), (2, 15), (4, 15)]);
    }
}
