part of '../clock_face.dart';

/// Fatias da areia: cada uma leva a sua cor do degradê.
const _grains = 30;

/// Altura do vidro da ampulheta, do gargalo à tampa.
const _glass = 0.86;

/// Cor do degradê da areia, de 0 no alto a 1 embaixo.
Color _grain(double depth) {
  const sand = ClockInks.sand;
  if (depth < 0.5) return _mix(sand[0], sand[1], depth * 2);
  return _mix(sand[1], sand[2], depth * 2 - 1);
}

/// Meia largura do vidro à distância dada do gargalo.
double _glassWidth(double y) {
  final open = 1 - math.min(y.abs() / _glass, 1);
  return 0.08 + 0.62 * (1 - math.pow(open, 2.2));
}

/// Trenzinho, lago e ampulheta: cada um tem o seu mundo e o seu movimento.
extension on _Dial {
  /// Ponto em frações de [half] a partir do centro.
  Offset xy(double x, double y) => center + Offset(x, y) * half;

  /// Estrela de quatro pontas.
  Path glint(Offset middle, double size) {
    final reach = size * half;
    Offset tip(double x, double y) => middle + Offset(x, y) * reach;
    return Path()
      ..start(tip(0, -1))
      ..quad(tip(0.12, -0.12), tip(1, 0))
      ..quad(tip(0.12, 0.12), tip(0, 1))
      ..quad(tip(-0.12, 0.12), tip(-1, 0))
      ..quad(tip(-0.12, -0.12), tip(0, -1))
      ..close();
  }

  void block((double, double) corner, (double, double) size, double radius, Color ink) {
    final rect = xy(corner.$1, corner.$2) & Size(size.$1 * half, size.$2 * half);
    canvas.drawRRect(
      RRect.fromRectAndRadius(rect, Radius.circular(radius * half)),
      Paint()..color = ink,
    );
  }

  /// Trenzinho: anda na linha conforme o bloco avança, com mato e casinhas em volta.
  void train() {
    const rail = 0.72;
    disc(rail - 0.03, theme.card);
    for (var tree = 0; tree < 14; tree++) {
      _scenery((tree + 0.6 * _scatter(tree)) / 14, tree, rail);
    }
    for (var tie = 0; tie < 60; tie++) {
      final turn = tie / 60;
      final ink = turn < progress ? _mix(theme.card, color, 0.5) : track;
      segment(at(turn, rail - 0.045), at(turn, rail + 0.005), ink, 0.022);
    }
    band(rail, 0.03);
    _wagons(rail);
    _engine((progress, rail));
  }

  /// Um pinheiro ou, de vez em quando, uma casinha.
  void _scenery(double turn, int tree, double rail) {
    Path shape((double, double) place, List<(double, double)> corners) =>
        _polygon([for (final (x, y) in corners) spot(place, x, y)]);
    final foot = (turn, rail);
    if (tree % 5 == 2) {
      const wall = [(-0.06, 0.0), (0.06, 0.0), (0.06, 0.1), (-0.06, 0.1)];
      fill(shape(foot, wall), _mix(theme.card, land.wood, 0.45));
      fill(shape(foot, const [(-0.085, 0.09), (0.085, 0.09), (0.0, 0.175)]), land.wood);
      dot(spot(foot, 0, 0.05), half * 0.022, sunColor);
      return;
    }
    final height = 0.1 + 0.08 * _scatter(tree + 30);
    final leaf = _mix(theme.card, land.leaf, 0.55 + 0.3 * _scatter(tree + 60));
    for (final (low, wide) in [(0.02, 0.05), (height * 0.45, 0.038)]) {
      fill(shape(foot, [(-wide, low), (wide, low), (0.0, low + height * 0.62)]), leaf);
    }
  }

  void _car((double, double) place, List<(double, double)> corners, Color ink) =>
      fill(_polygon([for (final (x, y) in corners) spot(place, x, y)]), ink);

  Color get _iron => _mix(theme.text, color, 0.2);

  void _wheels((double, double) place) {
    for (final along in const [-0.06, 0.06]) {
      final axle = spot(place, along, 0.035);
      dot(axle, half * 0.034, _iron);
      dot(axle, half * 0.014, theme.card);
    }
  }

  void _wagons(double rail) {
    final step = 0.235 / (rail * _tau);
    final coats = [_mix(color, sunColor, 0.65), _mix(color, theme.card, 0.3)];
    for (var index = 0; index < coats.length; index++) {
      final place = (progress - (index + 1) * step, rail);
      segment(spot(place, 0.08, 0.055), spot(place, 0.15, 0.055), _iron, 0.018);
      for (final (along, size) in const [(-0.045, 0.04), (0.0, 0.05), (0.045, 0.038)]) {
        dot(spot(place, along, 0.14), size * half, land.leaf);
      }
      const wagon = [(-0.085, 0.045), (0.085, 0.045), (0.1, 0.145), (-0.1, 0.145)];
      _car(place, wagon, coats[index]);
      _wheels(place);
    }
  }

  void _engine((double, double) place) {
    for (var puff = 0; puff < 3; puff++) {
      final age = (puff / 3 + time * 0.35) % 1;
      final smoke = _faded(theme.muted, 0.34 * (1 - age));
      dot(spot(place, 0.07 - age * 0.2, 0.225 + age * 0.045), half * (0.018 + age * 0.03), smoke);
    }
    const boiler = [(-0.1, 0.045), (0.105, 0.045), (0.105, 0.125), (-0.1, 0.125)];
    const cabin = [(-0.115, 0.045), (-0.015, 0.045), (-0.015, 0.2), (-0.115, 0.2)];
    const roof = [(-0.135, 0.195), (0.005, 0.195), (-0.005, 0.225), (-0.125, 0.225)];
    const pane = [(-0.09, 0.125), (-0.04, 0.125), (-0.04, 0.175), (-0.09, 0.175)];
    const funnel = [(0.045, 0.12), (0.08, 0.12), (0.092, 0.2), (0.033, 0.2)];
    _car(place, boiler, color);
    _car(place, cabin, color);
    _car(place, roof, _iron);
    _car(place, pane, sunColor);
    _car(place, funnel, _iron);
    dot(spot(place, 0.112, 0.09), half * 0.022, sunColor);
    _wheels(place);
  }

  /// Lago de borda fina: uma carpa marca a hora e a outra nada do lado oposto.
  void koi() {
    final water = theme.dark ? ClockInks.waterDark : ClockInks.waterLight;
    disc(0.93, water);
    for (var ripple = 0; ripple < 7; ripple++) {
      final turn = ripple / 7 + 0.05 * _scatter(ripple);
      final radius = 0.7 + 0.18 * _scatter(ripple + 8);
      final shift = 0.008 * math.sin(time * 1.1 + ripple);
      final turns = (turn + shift, turn + shift + 0.05);
      arc(radius, turns, _mix(water, ClockInks.white, 0.32), 0.011);
    }
    _lilies(water);
    _blossoms();
    final drift = 0.012 * math.sin(time * 0.8);
    final [orange, white] = ClockInks.koi;
    _carp(progress + 0.5 - drift, (white, orange));
    _carp(progress + drift, (orange, white));
    disc(0.645, theme.card);
    band(0.945, 0.05);
  }

  /// Vitórias-régias.
  void _lilies(Color water) {
    const pads = [
      (0.13, 0.87, 0.085),
      (0.18, 0.74, 0.055),
      (0.46, 0.72, 0.06),
      (0.62, 0.87, 0.08),
      (0.87, 0.75, 0.065),
    ];
    for (final (turn, radius, size) in pads) {
      final middle = at(turn, radius);
      final leaf = _polygon([
        middle,
        for (var step = 0; step <= 16; step++)
          _polar(middle, turn * 40 + 0.4 + step / 16 * 5.5, size * half),
      ]);
      fill(leaf, _mix(water, land.leaf, 0.75));
    }
  }

  void _blossoms() {
    for (final (turn, tint) in [(0.12, theme.vivid), (0.63, sunColor)]) {
      final heart = at(turn, 0.87);
      final reach = half * 0.026;
      for (var petal = 0; petal < 5; petal++) {
        dot(_polar(heart, petal / 5 * _tau, reach), reach * 0.8, _mix(tint, ClockInks.white, 0.55));
      }
    }
  }

  /// Carpa vista de cima, com o focinho em [nose], curvada com o lago.
  void _carp(double nose, (Color, Color) coats) {
    final (coat, patch) = coats;
    Offset side(double s, double out) {
      final sway = 0.03 * s * math.sin(time * 4.5 - s * 4);
      return at(nose - s * 0.105, 0.785 + sway + out);
    }

    dot(side(0.5, -0.03), half * 0.05, _faded(ClockInks.night, 0.08));
    _finsAndTail(side, coat);
    double girth(double s) =>
        0.066 * math.max(math.sin(math.pi * math.pow(0.1 + 0.9 * s, 0.62)), 0) + 0.006;
    final back = [for (var i = 0; i <= 12; i++) i / 12];
    fill(
      _polygon([
        for (final s in back) side(s, girth(s)),
        for (final s in back.reversed) side(s, -girth(s)),
      ]),
      coat,
    );
    for (final (s, out, size) in const [
      (0.16, 0.0, 0.034),
      (0.42, 0.018, 0.036),
      (0.66, -0.008, 0.026),
    ]) {
      dot(side(s, out), half * size, patch);
    }
    for (final eye in const [-0.034, 0.034]) {
      dot(side(0.11, eye), half * 0.01, ClockInks.night);
    }
  }

  void _finsAndTail(Offset Function(double, double) side, Color coat) {
    for (final wing in const [-1.0, 1.0]) {
      final fin = Path()
        ..start(side(0.25, wing * 0.045))
        ..quad(side(0.36, wing * 0.13), side(0.55, wing * 0.105))
        ..quad(side(0.48, wing * 0.06), side(0.45, wing * 0.04))
        ..close();
      fill(fin, _faded(_mix(coat, ClockInks.white, 0.4), 0.85));
    }
    final tail = Path()
      ..start(side(0.88, 0))
      ..quad(side(1.1, 0.07), side(1.38, 0.075))
      ..quad(side(1.2, 0.01), side(1.32, -0.06))
      ..quad(side(1.08, -0.05), side(0.88, 0))
      ..close();
    fill(tail, _mix(coat, ClockInks.white, 0.35));
  }

  /// Ampulheta de latão: a areia estelar desce para o fundo e o medalhão guarda a hora.
  void hourglass() {
    const brass = ClockInks.brass;
    _pillars();
    final rows = [for (var i = 0; i <= _grains; i++) -_glass + 2 * _glass * i / _grains];
    final glass = _polygon([
      for (final y in rows) xy(-_glassWidth(y), y),
      for (final y in rows.reversed) xy(_glassWidth(y), y),
    ]);
    fill(glass, _mix(theme.card, ClockInks.gems[0], 0.13));
    _sand();
    stroke(glass, _mix(theme.card, ClockInks.gems[0], 0.42), 0.02);
    _lid(-0.98, -0.92);
    _lid(0.86, 0.92);
    disc(0.645, brass[0]);
    disc(0.63, brass[1]);
    disc(0.59, theme.card);
    band(0.608, 0.03);
  }

  void _pillars() {
    const brass = ClockInks.brass;
    for (final x in const [-0.86, 0.79]) {
      block((x, -0.9), (0.07, 1.8), 0.02, brass[1]);
      block((x + 0.015, -0.9), (0.018, 1.8), 0, brass[2]);
    }
    for (final x in const [-0.825, 0.825]) {
      for (final (y, size) in const [(-0.6, 0.055), (0.0, 0.075), (0.6, 0.055)]) {
        dot(xy(x, y), size * half, brass[0]);
        dot(xy(x - 0.008, y - 0.008), size * 0.68 * half, brass[1]);
      }
    }
  }

  /// Tampa de latão com as pedras.
  void _lid(double y, double gemsAt) {
    const brass = ClockInks.brass;
    block((-0.92, y), (1.84, 0.12), 0.035, brass[0]);
    block((-0.9, y + 0.012), (1.8, 0.085), 0.03, brass[1]);
    block((-0.86, y + 0.022), (1.72, 0.016), 0, brass[2]);
    for (var index = 0; index < 5; index++) {
      final x = -0.6 + 0.3 * index;
      final facet = _polygon([
        xy(x, gemsAt - 0.04),
        xy(x + 0.05, gemsAt),
        xy(x, gemsAt + 0.04),
        xy(x - 0.05, gemsAt),
      ]);
      fill(facet, ClockInks.gems[index % 3]);
    }
  }

  void _sand() {
    // O medalhão cobre o meio: a areia anda só na faixa que aparece.
    final travel = 0.36 * progress;
    if (progress < 0.999) {
      _heap(-0.8 + travel, -0.1);
      segment(xy(0, 0.5), xy(0, 0.84), ClockInks.sand[2], 0.02);
    }
    if (progress > 0.001) _heap(0.84 - travel, 0.84);
    _stardust(travel);
  }

  void _heap(double from, double to) {
    final depth = (to - from) / _grains;
    for (var row = 0; row < _grains; row++) {
      final y = from + depth * row;
      // Uma sobra embaixo cobre a emenda entre as fatias.
      final low = math.min(y + depth * 1.3, to);
      final top = _glassWidth(y) - 0.012;
      final base = _glassWidth(low) - 0.012;
      final slice = _polygon([xy(-top, y), xy(top, y), xy(base, low), xy(-base, low)]);
      fill(slice, _grain(row / _grains));
    }
  }

  void _stardust(double travel) {
    for (var star = 0; star < 16; star++) {
      final x = (_scatter(star) * 2 - 1) * 0.6;
      final y = star.isOdd
          ? 0.84 - _scatter(star + 20) * travel
          : -0.8 + travel + _scatter(star + 20) * 0.3;
      if (Offset(x, y).distance < 0.66 || x.abs() > _glassWidth(y) - 0.05) continue;
      final pulse = 0.65 + 0.35 * math.sin(time * 2.2 + star);
      final size = 0.02 + 0.018 * _scatter(star + 40) * pulse;
      fill(glint(xy(x, y), size), _faded(ClockInks.white, 0.95));
    }
  }
}
