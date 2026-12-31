part of '../clock_face.dart';

/// Lado do mostrador da ficha, em pontos.
const _pixels = 26;

/// Eclipse, bolhas, rosa dos ventos e ficha de fliperama.
extension on _Dial {
  /// Eclipse: a lua no meio, a coroa do sol em volta e o anel de diamante.
  void eclipse() {
    disc(0.99, ClockInks.night);
    for (var step = 0; step < 8; step++) {
      final glow = _mix(ClockInks.nightGlow, ClockInks.corona[1], 0.35);
      disc(0.93 - 0.035 * step, _faded(glow, 0.1));
    }
    _corona();
    for (final (radius, alpha) in const [(0.71, 0.22), (0.69, 0.35), (0.67, 1.0)]) {
      disc(radius, _faded(ClockInks.corona[0], alpha));
    }
    disc(0.655, ClockInks.sun);
    disc(0.63, ClockInks.moon);
    for (final (turn, radius, size) in const [
      (0.06, 0.52, 0.05),
      (0.36, 0.53, 0.06),
      (0.43, 0.42, 0.03),
      (0.62, 0.53, 0.045),
      (0.83, 0.54, 0.04),
    ]) {
      dot(at(turn, radius), size * half, ClockInks.crater);
    }
    _eclipseRing();
    _diamond();
  }

  /// Estrelas e raios do sol.
  void _corona() {
    for (var star = 0; star < 34; star++) {
      final place = at(_scatter(star), 0.7 + 0.27 * _scatter(star + 40));
      final light = 0.35 + 0.5 * _scatter(star + 80);
      dot(place, math.max(0.007 * half, 0.6), _faded(ClockInks.white, light));
    }
    for (var ray = 0; ray < 56; ray++) {
      final turn = (ray + 0.6 * _scatter(ray)) / 56 + time * 0.004;
      final breath = 0.014 * math.sin(time * 1.3 + ray * 1.7);
      final long = ray % 4 == 0 ? 0.1 : 0.045;
      final tip = 0.67 + long + 0.05 * _scatter(ray + 9) + breath;
      final beam = _polygon([at(turn - 0.007, 0.64), at(turn, tip), at(turn + 0.007, 0.64)]);
      fill(beam, _faded(ClockInks.corona[ray % 2], 0.75));
    }
  }

  void _diamond() {
    final place = at(0.125, 0.645);
    final pulse = 1 + 0.16 * math.sin(time * 1.9);
    for (final (size, alpha) in const [(0.12, 0.16), (0.08, 0.3), (0.045, 0.9)]) {
      dot(place, size * pulse * half, _faded(ClockInks.white, alpha));
    }
    fill(glint(place, 0.19 * pulse), ClockInks.white);
  }

  void _eclipseRing() {
    for (var tick = 0; tick < 60; tick++) {
      final turn = tick / 60;
      final ink = turn < progress ? ClockInks.sun : ClockInks.eclipseTick;
      final (from, width) = tick % 5 == 0 ? (0.918, 0.018) : (0.937, 0.008);
      segment(at(turn, from), at(turn, 0.958), ink, width);
    }
    hoop(0.87, ClockInks.eclipseTrack, 0.045);
    if (progress > 0.001) {
      arc(0.87, (0, progress), ClockInks.gold, 0.045);
      arc(0.87, (0, progress), ClockInks.goldGleam, 0.012);
    }
    final tip = at(progress, 0.87);
    dot(tip, half * 0.085, _faded(ClockInks.gold, 0.3));
    dot(tip, half * 0.05, ClockInks.corona[1]);
    dot(tip, half * 0.036, ClockInks.sun);
  }

  /// Bolhas de ar em volta de uma grande: cada uma se enche a seu tempo.
  void bubbles() {
    const count = 14;
    final shine = _mix(theme.card, ClockInks.white, 0.7);
    for (var bubble = 0; bubble < count; bubble++) {
      final wobble = math.sin(time * 1.5 + bubble * 1.9);
      final size = const [0.105, 0.07, 0.09, 0.058][bubble % 4];
      final place = at(bubble / count + 0.003 * wobble, 0.835 + 0.012 * wobble);
      final empty = _mix(theme.card, color, 0.16);
      dot(place, size * half, _mix(empty, color, share(bubble, count)));
      canvas.drawCircle(place, size * half, _pen(_mix(theme.card, color, 0.55), 0.014));
      dot(place - Offset(size, size) * (0.36 * half), size * 0.24 * half, shine);
    }
    disc(0.69, theme.card);
    band(0.67, 0.03);
    final rim = _mix(theme.card, color, 0.22);
    for (final (from, to, width) in const [
      (0.79, 0.9, 0.035),
      (0.925, 0.94, 0.035),
      (0.3, 0.38, 0.02),
    ]) {
      arc(0.6, (from, to), rim, width);
    }
  }

  /// Rosa dos ventos: a agulha vermelha aponta a hora.
  void compass() {
    final ink = _mix(theme.text, land.wood, 0.45);
    final pale = _mix(theme.card, land.wood, 0.35);
    disc(0.97, _mix(theme.card, land.wood, 0.16));
    for (final ring in const [0.97, 0.86]) {
      hoop(ring, ink, 0.014);
    }
    for (var tick = 0; tick < 72; tick++) {
      final turn = tick / 72;
      final from = tick % 6 == 0 ? 0.89 : 0.925;
      segment(at(turn, from), at(turn, 0.955), turn < progress ? color : pale, 0.014);
    }
    _windRose(ink);
    disc(0.645, theme.card);
    hoop(0.645, ink, 0.014);
    hoop(0.61, pale, 0.01);
    _needle();
  }

  void _windRose(Color ink) {
    for (var point = 0; point < 16; point++) {
      final turn = point / 16;
      final (tip, wide) = switch (point % 4) {
        0 => (0.9, 0.05),
        2 => (0.81, 0.036),
        _ => (0.71, 0.02),
      };
      final dark = turn < progress ? color : ink;
      for (final (side, tint) in [(-1.0, dark), (1.0, _mix(theme.card, dark, 0.2))]) {
        final blade = _polygon([at(turn, 0.5), at(turn + side * wide, 0.56), at(turn, tip)]);
        fill(blade, tint);
        stroke(blade, dark, 0.008);
      }
    }
  }

  void _needle() {
    final tremble = 0.006 * math.sin(time * 3.1) * math.cos(time * 0.7);
    final hand = progress + tremble;
    fill(
      _polygon([at(hand - 0.018, 0.645), at(hand, 0.955), at(hand + 0.018, 0.645)]),
      ClockInks.copper,
    );
    final hub = at(hand, 0.645);
    dot(hub, half * 0.05, ClockInks.copper);
    dot(hub, half * 0.022, ClockInks.brass[2]);
  }

  /// Ficha de fliperama: a borda de pontos acende e um brilho atravessa.
  void coin() {
    const cell = 2 / _pixels;
    final sweep = (time * 0.9) % 5 * 1.6 - 1.9;
    // Um fio a mais evita a fresta entre os pontos.
    final side = cell + 0.6 / math.max(half, 1);
    disc(0.68, theme.card);
    for (var index = 0; index < _pixels * _pixels; index++) {
      final x = (index % _pixels + 0.5) * cell - 1;
      final y = (index ~/ _pixels + 0.5) * cell - 1;
      final reach = Offset(x, y).distance;
      if (reach < 0.66 || reach >= 1) continue;
      final lit = (math.atan2(y, x) / _tau + 0.25) % 1 < progress;
      final edge = reach < 0.735 || reach >= 0.92;
      block((x - cell * 0.5, y - cell * 0.5), (side, side), 0, _pixel(lit, edge, x + y - sweep));
    }
  }

  Color _pixel(bool lit, bool edge, double gleam) {
    final unlit = _mix(theme.card, theme.muted, 0.24);
    return switch ((lit, edge)) {
      (true, true) => ClockInks.brass[0],
      (true, false) => gleam.abs() < 0.13 ? ClockInks.sun : ClockInks.gold,
      (false, true) => _mix(unlit, theme.muted, 0.35),
      (false, false) => unlit,
    };
  }
}
