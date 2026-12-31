import 'dart:ui';

/// Cores fixas dos mostradores, as mesmas de `clock_face.rs` e `rare.rs` no computador.
abstract final class ClockInks {
  static const flame = Color(0xFFF59A3C);
  static const flameCore = Color(0xFFFFE08A);
  static const vinyl = Color(0xFF242028);
  static const vinylGroove = Color(0xFF453F4C);
  static const vinylShine = Color(0xFFD8DCF0);
  static const nightSky = Color(0xFF333B5E);
  static const moonlight = Color(0xFFFFE7AE);
  static const white = Color(0xFFFFFFFF);
  static const night = Color(0xFF171238);
  static const nightGlow = Color(0xFF3A2358);
  static const moon = Color(0xFF141130);
  static const crater = Color(0xFF211C48);
  static const corona = [Color(0xFFFFD98A), Color(0xFFFF9F45)];
  static const sun = Color(0xFFFFE8B0);
  static const gold = Color(0xFFFFCF6B);
  static const goldGleam = Color(0xFFFFF3C4);
  static const eclipseTick = Color(0xFF6F66A6);
  static const eclipseTrack = Color(0xFF3D3566);
  static const brass = [Color(0xFF8A5A16), Color(0xFFD99E36), Color(0xFFFFE39A)];
  static const gems = [Color(0xFF5FB0E5), Color(0xFFE2607F), Color(0xFF6FCF97)];
  static const sand = [Color(0xFF7A5CF0), Color(0xFFD95AA8), Color(0xFFFFC45E)];
  static const copper = Color(0xFF9C3B2A);
  static const koi = [Color(0xFFEE6C3A), Color(0xFFFFF6EA)];
  static const waterLight = Color(0xFFA9D8D4);
  static const waterDark = Color(0xFF1F4A58);

  /// O sol das paisagens (`sun_color` do tema), no claro e no escuro.
  static const daySun = Color(0xFFF2C27D);
  static const duskSun = Color(0xFFA88652);

  /// Folha e madeira da paisagem de cada tema (`landscape` em `theme.rs`), no claro e no escuro.
  static const land = {
    'oliva': (_oliveDay, _oliveDusk),
    'menta': (
      (leaf: Color(0xFF4F8F6A), wood: Color(0xFFC2A27A)),
      (leaf: Color(0xFF6FAE86), wood: Color(0xFF75624A)),
    ),
    'cyber': (
      (leaf: Color(0xFF4B8A78), wood: Color(0xFFA08F8A)),
      (leaf: Color(0xFF6FB3A0), wood: Color(0xFF5D5566)),
    ),
    'amber': (
      (leaf: Color(0xFF6F8A4A), wood: Color(0xFFB5834F)),
      (leaf: Color(0xFF9AAB62), wood: Color(0xFF7A5836)),
    ),
    'sakura': (
      (leaf: Color(0xFF6A9560), wood: Color(0xFFA9796A)),
      (leaf: Color(0xFF8DBB7F), wood: Color(0xFF6D4C48)),
    ),
    'lavanda': (
      (leaf: Color(0xFF6A8A66), wood: Color(0xFFB49A86)),
      (leaf: Color(0xFF8AB084), wood: Color(0xFF6A5854)),
    ),
    'barro': (
      (leaf: Color(0xFF74854A), wood: Color(0xFFB97F56)),
      (leaf: Color(0xFF9FAA66), wood: Color(0xFF7C5538)),
    ),
    'aquario': (
      (leaf: Color(0xFF3FAE7A), wood: Color(0xFFB99A66)),
      (leaf: Color(0xFF4FB08C), wood: Color(0xFF6E6552)),
    ),
    'navegacao': (
      (leaf: Color(0xFF7A8A4A), wood: Color(0xFF8A5A30)),
      (leaf: Color(0xFF9AA35E), wood: Color(0xFF7E5A36)),
    ),
    'fliperama': (
      (leaf: Color(0xFF249A62), wood: Color(0xFF6B4FB0)),
      (leaf: Color(0xFF6FE08A), wood: Color(0xFF503C8E)),
    ),
  };

  static const _oliveDay = (leaf: Color(0xFF5D8A55), wood: Color(0xFFB89B72));
  static const _oliveDusk = (leaf: Color(0xFF7CAB72), wood: Color(0xFF756248));
}
