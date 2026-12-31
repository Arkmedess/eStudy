import 'dart:math';

import 'package:material_ui/material_ui.dart';

import '../../theme/tokens.dart';

/// Mostrador com marcas de minuto, arco de andamento, a planta do bloco e o tempo.
class FocusDial extends StatelessWidget {
  const FocusDial({
    required this.totalSeconds,
    required this.leftSeconds,
    required this.paused,
    this.plant,
    this.note,
    super.key,
  });

  final int totalSeconds;
  final int leftSeconds;
  final bool paused;

  /// A planta que cresce com o bloco.
  final Widget? plant;
  final String? note;

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    final text = Theme.of(context).textTheme;
    final minutes = '${leftSeconds ~/ 60}'.padLeft(2, '0');
    final seconds = '${leftSeconds % 60}'.padLeft(2, '0');
    return Semantics(
      label: 'Faltam ${leftSeconds ~/ 60} minutos${paused ? ', em pausa' : ''}',
      excludeSemantics: true,
      child: CustomPaint(
        painter: _DialPainter(
          progress: 1 - leftSeconds / totalSeconds,
          face: c.card,
          track: c.border,
          mark: c.muted,
          arc: paused ? c.warning : c.vivid,
        ),
        child: Padding(
          padding: const EdgeInsets.all(Space.s8),
          child: FittedBox(
            fit: BoxFit.scaleDown,
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                ?plant,
                Text('$minutes:$seconds', style: text.displayLarge),
                if (note case final note?) Text(note, style: text.bodyMedium),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

class _DialPainter extends CustomPainter {
  const _DialPainter({
    required this.progress,
    required this.face,
    required this.track,
    required this.mark,
    required this.arc,
  });

  final double progress;
  final Color face;
  final Color track;
  final Color mark;
  final Color arc;

  @override
  void paint(Canvas canvas, Size size) {
    const stroke = 8.0;
    final center = size.center(Offset.zero);
    final radius = size.shortestSide / 2 - stroke / 2;
    final line = Paint()
      ..style = PaintingStyle.stroke
      ..strokeCap = StrokeCap.round
      ..strokeWidth = stroke
      ..color = track;
    canvas
      ..drawCircle(center, radius, Paint()..color = face)
      ..drawCircle(center, radius, line);
    _marks(canvas, center, radius - stroke * 1.6);
    if (progress > 0) {
      final box = Rect.fromCircle(center: center, radius: radius);
      canvas.drawArc(box, -pi / 2, 2 * pi * progress, false, line..color = arc);
    }
  }

  void _marks(Canvas canvas, Offset center, double radius) {
    final tick = Paint()
      ..color = mark
      ..strokeCap = StrokeCap.round;
    for (var minute = 0; minute < 60; minute++) {
      final long = minute % 5 == 0;
      final way = Offset.fromDirection(minute * pi / 30);
      tick.strokeWidth = long ? 1.75 : 1;
      canvas.drawLine(center + way * radius, center + way * (radius - (long ? 7 : 3)), tick);
    }
  }

  @override
  bool shouldRepaint(_DialPainter old) =>
      old.progress != progress || old.arc != arc || old.face != face;
}
