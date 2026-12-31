part of '../clock_face.dart';

/// Os mostradores comuns, parados.
extension on _Dial {
  /// Anel com marcas em volta.
  void marks() {
    disc(0.66, theme.card);
    band(0.68, 0.15);
    for (var mark = 0; mark < 24; mark++) {
      final turn = mark / 24;
      final ink = turn < progress ? color : track;
      segment(at(turn, 0.88), at(turn, 0.97), ink, 0.035);
    }
  }

  /// Anel liso com o enfeite do tema na ponta.
  void ring() {
    disc(0.8, theme.card);
    band(0.84, 0.13);
    final tip = at(progress, 0.84);
    dot(tip, half * 0.125, theme.card);
    canvas.drawCircle(tip, half * 0.125, _pen(color, 0.028));
    motif(tip, half * 0.078, (color, theme.card));
  }

  /// Um ponto por minuto e uma lua que dá a volta.
  void orbit() {
    disc(0.73, _mix(theme.card, color, 0.05));
    hoop(0.73, track, 0.012);
    for (var minute = 0; minute < 60; minute++) {
      final turn = minute / 60;
      final ink = turn < progress ? color : track;
      final size = minute % 5 == 0 ? 0.026 : 0.015;
      dot(at(turn, 0.86), math.max(size * half, 1), ink);
    }
    final moon = at(progress, 0.86);
    dot(moon, half * 0.135, _faded(color, 0.22));
    dot(moon, half * 0.088, color);
    dot(moon - Offset(half * 0.026, half * 0.022), half * 0.026, _mix(color, theme.card, 0.45));
    const stars = [
      (-0.86, -0.82, 0.07),
      (0.9, -0.78, 0.045),
      (0.84, 0.86, 0.065),
      (-0.9, 0.8, 0.04),
    ];
    for (final (x, y, size) in stars) {
      motif(center + Offset(x, y) * half, size * half, (_faded(color, 0.55), theme.card));
    }
  }

  /// Temporizador de cozinha: corpo esmaltado, marcas e o botão no alto.
  void kitchen() {
    final knob = Rect.fromLTWH(
      center.dx - half * 0.1,
      center.dy - half * 0.99,
      half * 0.2,
      half * 0.2,
    );
    canvas.drawRRect(
      RRect.fromRectAndRadius(knob, Radius.circular(half * 0.05)),
      Paint()..color = _mix(color, theme.text, 0.25),
    );
    disc(0.93, _mix(color, theme.card, 0.22));
    disc(0.83, theme.card);
    _kitchenTicks();
    band(0.69, 0.07);
    final tip = at(progress, 0.69);
    dot(tip, half * 0.062, color);
    dot(tip, half * 0.026, theme.card);
  }

  void _kitchenTicks() {
    for (var minute = 0; minute < 60; minute++) {
      final turn = minute / 60;
      final major = minute % 5 == 0;
      if (!major && half < 100) continue;
      final (from, width, ink) = major ? (0.755, 0.02, theme.muted) : (0.78, 0.009, track);
      segment(at(turn, from), at(turn, 0.8), ink, width);
    }
  }

  /// Uma pétala a cada doze avos do bloco; a da vez vai ganhando cor.
  void flower() {
    final pale = _mix(theme.card, color, 0.2);
    for (var petal = 0; petal < 12; petal++) {
      final turn = petal / 12;
      final shape = Path()
        ..start(at(turn, 0.5))
        ..cubic(at(turn - 0.045, 0.66), at(turn - 0.04, 0.96), at(turn - 0.008, 0.97))
        ..line(at(turn, 0.92))
        ..line(at(turn + 0.008, 0.97))
        ..cubic(at(turn + 0.04, 0.96), at(turn + 0.045, 0.66), at(turn, 0.5))
        ..close();
      fill(shape, _mix(pale, color, share(petal, 12)));
    }
    disc(0.63, theme.card);
    hoop(0.63, pale, 0.02);
  }

  /// Folhas de um lado e do outro do ramo, que ganham cor uma a uma.
  void leaves() {
    final pale = _mix(theme.card, color, 0.24);
    disc(0.7, theme.card);
    hoop(0.8, pale, 0.025);
    for (var leaf = 0; leaf < 24; leaf++) {
      final turn = leaf / 24;
      // Para fora e para dentro do ramo, sempre apontando adiante.
      final (tip, spine) = leaf.isEven ? (0.97, 0.82) : (0.66, 0.79);
      final outline = Path()
        ..start(at(turn, 0.8))
        ..quad(at(turn + 0.005, tip), at(turn + 0.058, tip))
        ..quad(at(turn + 0.05, spine), at(turn, 0.8))
        ..close();
      fill(outline, _mix(pale, color, share(leaf, 24)));
    }
  }

  /// Anel fino com seis braços de gelo; cada um acende quando o andamento passa por ele.
  void snowflake() {
    const branches = [
      (0.0, 0.7, 0.0, 0.97),
      (0.0, 0.76, 0.035, 0.86),
      (0.0, 0.76, -0.035, 0.86),
      (0.0, 0.85, 0.028, 0.94),
      (0.0, 0.85, -0.028, 0.94),
    ];
    disc(0.62, theme.card);
    band(0.62, 0.06);
    for (var arm = 0; arm < 6; arm++) {
      final turn = arm / 6;
      final ink = turn < progress ? color : _mix(theme.card, color, 0.3);
      for (final (from, near, to, far) in branches) {
        segment(at(turn + from, near), at(turn + to, far), ink, 0.034);
      }
      dot(at(turn + 0.5 / 6, 0.8), half * 0.03, ink);
    }
  }

  /// Bolo visto de cima: uma vela acende a cada doze avos do bloco.
  void candles() {
    final icing = _mix(theme.card, color, 0.3);
    for (var drop = 0; drop < 24; drop++) {
      dot(at(drop / 24, 0.67), half * 0.075, icing);
    }
    disc(0.65, theme.card);
    final waxes = [color, _mix(color, sunColor, 0.6)];
    for (var candle = 0; candle < 12; candle++) {
      _candle(candle, waxes[candle % 2]);
    }
  }

  void _candle(int candle, Color wax) {
    Offset side(double along, double out) => spot((candle / 12, 0.7), along, out);
    fill(_polygon([side(-0.03, 0), side(0.03, 0), side(0.03, 0.13), side(-0.03, 0.13)]), wax);
    segment(side(-0.02, 0.04), side(0.02, 0.085), theme.card, 0.014);
    segment(side(0, 0.13), side(0, 0.165), theme.muted, 0.01);
    final lit = share(candle, 12);
    if (lit <= 0) return;
    Path fire(double scale) {
      final reach = scale * (0.5 + 0.5 * lit);
      return Path()
        ..start(side(0, 0.145))
        ..quad(side(reach * 0.8, 0.16), side(0, 0.15 + reach * 2.2))
        ..quad(side(-reach * 0.8, 0.16), side(0, 0.145))
        ..close();
    }

    dot(side(0, 0.19), half * 0.06, _faded(ClockInks.flame, 0.25));
    fill(fire(0.06), ClockInks.flame);
    fill(fire(0.032), ClockInks.flameCore);
  }

  /// Disco de vinil: o sulco tocado ganha cor e o braço anda para dentro.
  void vinyl() {
    disc(0.95, ClockInks.vinyl);
    _vinylGloss();
    for (var groove = 0; groove < 5; groove++) {
      hoop(0.71 + groove * 0.046, ClockInks.vinylGroove, 0.006);
    }
    if (progress > 0.001) arc(0.8, (0, progress), color, 0.05);
    disc(0.66, color);
    disc(0.62, theme.card);
    _tonearm();
  }

  /// Fatias uma sobre a outra: o brilho some aos poucos para os lados.
  void _vinylGloss() {
    for (final sheen in const [0.12, 0.62]) {
      for (var step = 1; step <= 5; step++) {
        final wide = step * 0.012;
        final gloss = _polygon([
          at(sheen, 0),
          at(sheen - wide, 0.945),
          at(sheen, 0.95),
          at(sheen + wide, 0.945),
        ]);
        fill(gloss, _faded(ClockInks.vinylShine, 0.045));
      }
    }
  }

  void _tonearm() {
    final metal = _mix(theme.muted, theme.card, 0.35);
    final pivot = center + Offset(0.88, -0.84) * half;
    final needle = at(0.215, 0.9 - 0.18 * progress);
    final arm = Path()
      ..start(pivot)
      ..quad(center + Offset(0.97, -0.42) * half, needle);
    stroke(arm, theme.card, 0.062);
    stroke(arm, metal, 0.034);
    dot(needle, half * 0.048, sunColor);
    dot(pivot, half * 0.1, metal);
    dot(pivot, half * 0.045, theme.card);
  }

  /// Doze luas, da nova à cheia e de volta; as que passaram se iluminam.
  void moons() {
    disc(0.66, theme.card);
    hoop(0.83, track, 0.012);
    const radius = 0.115;
    for (var phase = 0; phase < 12; phase++) {
      final place = at(phase / 12, 0.83);
      final passed = share(phase, 12);
      final shade = _mix(_mix(theme.card, theme.muted, 0.3), ClockInks.nightSky, passed);
      final light = _mix(_mix(theme.card, theme.muted, 0.12), ClockInks.moonlight, passed);
      dot(place, half * (radius + 0.022), theme.card);
      dot(place, half * radius, shade);
      fill(_litSide(place, radius, phase / 12), light);
    }
  }

  /// Parte iluminada da lua: cresce pela direita até a cheia e míngua pela esquerda.
  Path _litSide(Offset moon, double radius, double cycle) {
    const round = 0.5523;
    final reach = radius * half;
    final (side, amount) = cycle <= 0.5 ? (1.0, cycle * 2) : (-1.0, 2 - cycle * 2);
    // Um fio de luz já na lua nova, para ela não sumir do mostrador.
    final double glow = math.max(amount, 0.08);
    final inner = 1 - 2 * glow;
    Offset point(double x, double y) => moon + Offset(side * x * reach, y * reach);
    return Path()
      ..start(point(0, -1))
      ..cubic(point(round, -1), point(1, -round), point(1, 0))
      ..cubic(point(1, round), point(round, 1), point(0, 1))
      ..cubic(point(inner * round, 1), point(inner, round), point(inner, 0))
      ..cubic(point(inner, -round), point(inner * round, -1), point(0, -1))
      ..close();
  }
}
