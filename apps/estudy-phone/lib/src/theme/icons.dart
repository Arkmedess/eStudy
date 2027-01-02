import 'package:material_ui/material_ui.dart';
import 'package:path_parsing/path_parsing.dart';

const _box = 'M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Z';
const _rays =
    'M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4';

/// Ícones de traço do projeto (`estudy-ui-kit/src/icons.rs`, base Lucide), em uma grade de 24.
enum Glyph {
  home('M3 10.5 12 3l9 7.5M5 9.5V20h14V9.5M9 20v-6h6v6'),
  flame('M12 2c2 3 6 6 6 11a6 6 0 1 1-12 0c0-3 2-6 4-8 0 2 1 3 2 3 0-2 0-4 0-6Z'),
  sun('M8 12a4 4 0 1 0 8 0a4 4 0 1 0-8 0$_rays'),
  tasks('${_box}M9 12l2 2 4-4'),
  habits('M17 2l4 4-4 4M3 11V9a4 4 0 0 1 4-4h14M7 22l-4-4 4-4M21 13v2a4 4 0 0 1-4 4H3'),
  timer('M10 2h4M12 14v-4M4 14a8 8 0 1 0 16 0a8 8 0 1 0-16 0'),
  study('M22 10 12 5 2 10l10 5 10-5ZM6 12v5c3 3 9 3 12 0v-5'),
  more('M4 4h6v6H4ZM14 4h6v6h-6ZM4 14h6v6H4ZM14 14h6v6h-6Z'),
  garden('M7 20h10M12 20v-9M12 11c0-4 3-7 7-7 0 4-3 7-7 7ZM12 13c0-4-3-6-7-6 0 4 3 6 7 6Z'),
  calendar(
    'M5 4h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2ZM16 2v4M8 2v4M3 10h18',
  ),
  book('M2 4h7a3 3 0 0 1 3 3v13a2 2 0 0 0-2-2H2ZM22 4h-7a3 3 0 0 0-3 3v13a2 2 0 0 1 2-2h8Z'),
  pencil('M17 3a2.8 2.8 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z'),
  money(
    'M19 7V4a1 1 0 0 0-1-1H5a2 2 0 0 0 0 4h15a1 1 0 0 1 1 1v4h-3a2 2 0 0 0 0 4h3a1 1 0 0 0 1-1v-2a1 1 0 0 0-1-1M3 5v14a2 2 0 0 0 2 2h15a1 1 0 0 0 1-1v-4',
  ),
  cloud('M17.5 19H9a7 7 0 1 1 6.7-9h1.8a4.5 4.5 0 1 1 0 9Z'),
  laptop(
    'M20 16V7a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v9m16 0H4m16 0 1.28 2.55a1 1 0 0 1-.9 1.45H3.62a1 1 0 0 1-.9-1.45L4 16',
  ),
  phone('M7 2h10a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2ZM12 18h.01'),
  archive(
    'M3 4h18a1 1 0 0 1 1 1v3a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1ZM4 9v9a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V9M10 13h4',
  ),
  key('M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10ZM9 12l2 2 4-4'),
  coin('M2 8a6 6 0 1 0 12 0a6 6 0 1 0-12 0M18.1 10.4A6 6 0 1 1 10.3 18M7 6h1v4'),
  plus('M12 5v14M5 12h14'),
  check('M5 12.5 10 17.5 19 6.5'),
  shop('M6 2 3 6v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6l-3-4ZM3 6h18M16 10a4 4 0 0 1-8 0'),
  medal('M6 8a6 6 0 1 0 12 0a6 6 0 1 0-12 0M8.5 13 7 22l5-3 5 3-1.5-9'),
  sound('M11 5 6 9H2v6h4l5 4ZM15.5 8.5a5 5 0 0 1 0 7M18.5 5.5a9 9 0 0 1 0 13'),
  journal('M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8ZM14 2v6h6M8 13h8M8 17h5'),
  next('M9 18l6-6-6-6'),
  back('M15 18l-6-6 6-6'),
  trash('M3 6h18M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2'),
  play('M6 3 20 12 6 21Z', filled: true),
  pause('M6 4h4v16H6ZM14 4h4v16h-4Z', filled: true),
  alert('M12 3l9 16H3ZM12 9v4M12 16h.01');

  const Glyph(this.data, {this.filled = false});

  /// Traçado no formato do atributo `d` do SVG.
  final String data;
  final bool filled;
}

/// Desenha um [Glyph] sem fonte de ícones.
class StudyIcon extends StatelessWidget {
  const StudyIcon(this.glyph, {this.size = 24, this.color, this.stroke = 1.75, super.key});

  final Glyph glyph;
  final double size;

  /// Largura do traço na grade de 24.
  final double stroke;
  final Color? color;

  @override
  Widget build(BuildContext context) {
    final ink = color ?? IconTheme.of(context).color ?? DefaultTextStyle.of(context).style.color!;
    return CustomPaint(size: Size.square(size), painter: _GlyphPainter(glyph, ink, stroke));
  }
}

class _GlyphPainter extends CustomPainter {
  const _GlyphPainter(this.glyph, this.color, this.stroke);

  final Glyph glyph;
  final Color color;
  final double stroke;

  static final _paths = <Glyph, Path>{};

  @override
  void paint(Canvas canvas, Size size) {
    canvas.scale(size.width / 24);
    final paint = Paint()
      ..color = color
      ..style = glyph.filled ? PaintingStyle.fill : PaintingStyle.stroke
      ..strokeWidth = stroke
      ..strokeCap = StrokeCap.round
      ..strokeJoin = StrokeJoin.round;
    canvas.drawPath(_paths[glyph] ??= _parse(glyph.data), paint);
  }

  static Path _parse(String data) {
    final pen = _Pen();
    writeSvgPathDataToPath(data, pen);
    return pen.path;
  }

  @override
  bool shouldRepaint(_GlyphPainter old) =>
      old.glyph != glyph || old.color != color || old.stroke != stroke;
}

class _Pen extends PathProxy {
  final path = Path();

  @override
  void moveTo(double x, double y) => path.moveTo(x, y);

  @override
  void lineTo(double x, double y) => path.lineTo(x, y);

  @override
  void cubicTo(double x1, double y1, double x2, double y2, double x3, double y3) =>
      path.cubicTo(x1, y1, x2, y2, x3, y3);

  @override
  void close() => path.close();
}
