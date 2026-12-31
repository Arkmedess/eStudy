import 'package:material_ui/material_ui.dart';

/// Ícones de traço do projeto (`estudy-ui-kit/src/icons.rs`, base Lucide), em uma grade de 24.
enum Glyph { sun, tasks, habits, timer, plus, check, play, pause, alert }

/// Desenha um [Glyph] sem fonte de ícones nem SVG.
class StudyIcon extends StatelessWidget {
  const StudyIcon(this.glyph, {this.size = 24, this.color, super.key});

  final Glyph glyph;
  final double size;
  final Color? color;

  @override
  Widget build(BuildContext context) {
    final ink = color ?? IconTheme.of(context).color ?? DefaultTextStyle.of(context).style.color!;
    return CustomPaint(size: Size.square(size), painter: _GlyphPainter(glyph, ink));
  }
}

class _GlyphPainter extends CustomPainter {
  const _GlyphPainter(this.glyph, this.color);

  final Glyph glyph;
  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    canvas.scale(size.width / 24);
    final filled = glyph == Glyph.play || glyph == Glyph.pause;
    final paint = Paint()
      ..color = color
      ..style = filled ? PaintingStyle.fill : PaintingStyle.stroke
      ..strokeWidth = 1.75
      ..strokeCap = StrokeCap.round
      ..strokeJoin = StrokeJoin.round;
    canvas.drawPath(_shape(glyph), paint);
  }

  @override
  bool shouldRepaint(_GlyphPainter old) => old.glyph != glyph || old.color != color;
}

Path _lines(List<List<double>> lines) {
  final path = Path();
  for (final points in lines) {
    path.moveTo(points[0], points[1]);
    for (var i = 2; i < points.length; i += 2) {
      path.lineTo(points[i], points[i + 1]);
    }
  }
  return path;
}

Path _bar(double x) =>
    Path()..addRRect(RRect.fromRectAndRadius(Rect.fromLTWH(x, 4, 4, 16), const Radius.circular(1)));

Path _shape(Glyph glyph) => switch (glyph) {
  Glyph.sun => _lines(const [
    [12, 2, 12, 4],
    [12, 20, 12, 22],
    [4.9, 4.9, 6.3, 6.3],
    [17.7, 17.7, 19.1, 19.1],
    [2, 12, 4, 12],
    [20, 12, 22, 12],
    [4.9, 19.1, 6.3, 17.7],
    [17.7, 6.3, 19.1, 4.9],
  ])..addOval(Rect.fromCircle(center: const Offset(12, 12), radius: 4)),
  Glyph.tasks => _lines(
    const [
      [9, 12, 11, 14, 15, 10],
    ],
  )..addRRect(RRect.fromRectAndRadius(const Rect.fromLTWH(3, 3, 18, 18), const Radius.circular(2))),
  Glyph.habits =>
    _lines(const [
        [17, 2, 21, 6, 17, 10],
        [7, 22, 3, 18, 7, 14],
      ])
      ..moveTo(3, 11)
      ..lineTo(3, 9)
      ..arcToPoint(const Offset(7, 5), radius: const Radius.circular(4))
      ..lineTo(21, 5)
      ..moveTo(21, 13)
      ..lineTo(21, 15)
      ..arcToPoint(const Offset(17, 19), radius: const Radius.circular(4))
      ..lineTo(3, 19),
  Glyph.timer => _lines(const [
    [10, 2, 14, 2],
    [12, 14, 12, 10],
  ])..addOval(Rect.fromCircle(center: const Offset(12, 14), radius: 8)),
  Glyph.plus => _lines(const [
    [12, 5, 12, 19],
    [5, 12, 19, 12],
  ]),
  Glyph.check => _lines(const [
    [5, 12.5, 10, 17.5, 19, 6.5],
  ]),
  Glyph.play => _lines(const [
    [6, 3, 20, 12, 6, 21, 6, 3],
  ]),
  Glyph.pause => _bar(6)..addPath(_bar(14), Offset.zero),
  Glyph.alert => _lines(const [
    [12, 3, 21, 19, 3, 19, 12, 3],
    [12, 9, 12, 13],
    [12, 16, 12.01, 16],
  ]),
};
