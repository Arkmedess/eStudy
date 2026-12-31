part of '../clock_face.dart';

/// Forma que se repete em cada tema (`motif.rs`).
enum _Motif { leaf, wave, star, bean, petal, bubble, rose, pixel }

_Motif _motifOf(String theme) => switch (theme) {
  'menta' => _Motif.wave,
  'cyber' => _Motif.star,
  'amber' => _Motif.bean,
  'sakura' || 'lavanda' => _Motif.petal,
  'aquario' => _Motif.bubble,
  'navegacao' => _Motif.rose,
  'fliperama' => _Motif.pixel,
  _ => _Motif.leaf,
};

/// `ink` puxado para `paper`, com a transparência de `ink`.
Color _blendLike(Color ink, Color paper, double amount) => _faded(_mix(ink, paper, amount), ink.a);

/// O enfeite do tema, com `r` do centro à ponta; `paper` é a cor por trás dele.
extension on _Dial {
  void motif(Offset middle, double r, (Color, Color) inks) {
    final (ink, paper) = inks;
    Offset point(double along, double across) => middle + Offset(along, across) * r;
    switch (_motifOf(look.theme)) {
      case _Motif.leaf:
        _leafMotif(point, r, inks);
      case _Motif.wave:
        final crest = Path()
          ..start(point(-1.2, 0.35))
          ..cubic(point(-0.7, -0.75), point(-0.25, -0.55), point(0, 0.1))
          ..cubic(point(0.3, 0.75), point(0.75, 0.55), point(1.2, -0.35));
        _inkLine(crest, ink, math.max(r * 0.42, 1.3));
      case _Motif.star:
        _starMotif(point, ink);
      case _Motif.bean:
        _beanMotif(point, r, inks);
      case _Motif.petal:
        final petal = Path()
          ..start(point(-1, 0))
          ..cubic(point(-0.4, -0.8), point(0.7, -0.85), point(1, -0.28))
          ..line(point(0.72, 0))
          ..line(point(1, 0.28))
          ..cubic(point(0.7, 0.85), point(-0.4, 0.8), point(-1, 0))
          ..close();
        fill(petal, ink);
      case _Motif.bubble:
        dot(middle, r, _blendLike(ink, paper, 0.55));
        canvas.drawCircle(
          middle,
          r * 0.88,
          Paint()
            ..color = ink
            ..style = PaintingStyle.stroke
            ..strokeWidth = (r * 0.22).clamp(0.8, 2.0),
        );
        dot(point(-0.34, -0.34), r * 0.2, paper);
      case _Motif.rose:
        _roseMotif(middle, r, inks);
      case _Motif.pixel:
        _pixelMotif(middle, r, ink);
    }
  }

  /// Traço com a espessura em pontos, sem relação com o tamanho do mostrador.
  void _inkLine(Path path, Color ink, double width) => canvas.drawPath(
    path,
    Paint()
      ..color = ink
      ..style = PaintingStyle.stroke
      ..strokeWidth = width
      ..strokeCap = StrokeCap.round,
  );

  void _leafMotif(Offset Function(double, double) point, double r, (Color, Color) inks) {
    final (ink, paper) = inks;
    final leaf = Path()
      ..start(point(-1, 0))
      ..quad(point(0, -0.95), point(1, 0))
      ..quad(point(0, 0.95), point(-1, 0))
      ..close();
    fill(leaf, ink);
    if (r <= 4) return;
    final vein = Path()
      ..start(point(-0.7, 0))
      ..line(point(0.55, 0));
    _inkLine(vein, paper, (r * 0.22).clamp(0.8, 2.0));
  }

  void _starMotif(Offset Function(double, double) point, Color ink) {
    final star = Path()
      ..start(point(0, -1))
      ..quad(point(0.16, -0.16), point(1, 0))
      ..quad(point(0.16, 0.16), point(0, 1))
      ..quad(point(-0.16, 0.16), point(-1, 0))
      ..quad(point(-0.16, -0.16), point(0, -1))
      ..close();
    fill(star, ink);
  }

  void _beanMotif(Offset Function(double, double) point, double r, (Color, Color) inks) {
    final (ink, paper) = inks;
    final bean = Path()
      ..start(point(-1, 0))
      ..cubic(point(-0.95, -0.85), point(0.95, -0.85), point(1, 0))
      ..cubic(point(0.95, 0.85), point(-0.95, 0.85), point(-1, 0))
      ..close();
    fill(bean, ink);
    final crease = Path()
      ..start(point(-0.85, 0))
      ..cubic(point(-0.3, -0.35), point(0.3, 0.35), point(0.85, 0));
    _inkLine(crease, paper, (r * 0.22).clamp(0.8, 2.0));
  }

  void _roseMotif(Offset middle, double r, (Color, Color) inks) {
    final (ink, paper) = inks;
    final blades = [(0.125, ink), (-0.125, _blendLike(ink, paper, 0.5))];
    for (var quarter = 0.0; quarter < 1; quarter += 0.25) {
      final tip = _polar(middle, quarter * _tau, r * 1.15);
      for (final (side, tint) in blades) {
        final elbow = _polar(middle, (quarter + side) * _tau, r * 0.34);
        fill(_polygon([middle, tip, elbow]), tint);
      }
    }
  }

  /// Coração de pontos; eles não giram para não sair da grade.
  void _pixelMotif(Offset middle, double r, Color ink) {
    final side = r * 0.4;
    const rows = ['.X.X.', 'XXXXX', 'XXXXX', '.XXX.', '..X..'];
    for (var row = 0; row < rows.length; row++) {
      for (var column = 0; column < 5; column++) {
        if (rows[row][column] != 'X') continue;
        final corner = middle + Offset(column - 2.5, row - 2.5) * side;
        canvas.drawRect(corner & Size.square(side + 0.2), Paint()..color = ink);
      }
    }
  }
}
