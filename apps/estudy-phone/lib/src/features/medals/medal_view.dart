import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../../bridge/api/medals.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';

/// Uma medalha: cinza com o anel andando, ou na cor da área quando ganha. Igual à do computador
/// (`estudy-ui-kit/src/medal.rs`).
class MedalView extends StatelessWidget {
  const MedalView(this.medal, {required this.size, super.key});

  final MedalItem medal;
  final double size;

  /// Desenho e cor de cada área, na ordem do núcleo.
  static const _areas = [
    (Glyph.timer, 2),
    (Glyph.study, 3),
    (Glyph.book, 4),
    (Glyph.tasks, 1),
    (Glyph.habits, 6),
    (Glyph.garden, 0),
  ];

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    final (glyph, color) = _areas[medal.area];
    final tone = c.category(color);
    final earned = medal.daysAgo != null;
    final disc = earned ? tone.chip : c.panel;
    final ink = earned ? tone.solid : Color.lerp(c.muted, c.panel, 0.4)!;
    return CustomPaint(
      size: Size.square(size),
      painter: _MedalPainter(
        ratio: earned ? 1 : medal.done / medal.needed,
        track: c.panel,
        arc: tone.solid,
        // O chip é translúcido: sobre o cartão ele vira uma cor cheia, e as pontas não somam.
        disc: Color.alphaBlend(disc, c.card),
        ink: ink,
      ),
      child: SizedBox.square(
        dimension: size,
        child: Center(
          child: StudyIcon(glyph, size: size * 0.34, color: ink),
        ),
      ),
    );
  }
}

class _MedalPainter extends CustomPainter {
  const _MedalPainter({
    required this.ratio,
    required this.track,
    required this.arc,
    required this.disc,
    required this.ink,
  });

  final double ratio;
  final Color track;
  final Color arc;
  final Color disc;
  final Color ink;

  static const _petals = 12;
  static const _dots = 32;

  @override
  void paint(Canvas canvas, Size size) {
    canvas.scale(size.width / 100);
    const center = Offset(50, 50);
    final ring = Paint()
      ..style = PaintingStyle.stroke
      ..strokeWidth = 4
      ..strokeCap = StrokeCap.round
      ..color = track;
    canvas.drawCircle(center, 45, ring);
    if (ratio > 0) {
      final box = Rect.fromCircle(center: center, radius: 45);
      canvas.drawArc(box, -math.pi / 2, 2 * math.pi * ratio.clamp(0, 1), false, ring..color = arc);
    }
    final fill = Paint()..color = disc;
    for (var n = 0; n < _petals; n++) {
      canvas.drawCircle(center + Offset.fromDirection(n * 2 * math.pi / _petals, 31), 9.5, fill);
    }
    canvas.drawCircle(center, 32, fill);
    final dot = Paint()..color = ink;
    for (var n = 0; n < _dots; n++) {
      canvas.drawCircle(center + Offset.fromDirection(n * 2 * math.pi / _dots, 27), 0.8, dot);
    }
  }

  @override
  bool shouldRepaint(_MedalPainter old) =>
      old.ratio != ratio || old.disc != disc || old.ink != ink || old.track != track;
}
