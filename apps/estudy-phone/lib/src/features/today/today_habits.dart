import 'dart:math';

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../../bridge/api.dart';
import '../../shared/panel.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';

/// Hábitos em botões redondos; o anel mostra quanto da meta da semana já foi.
class TodayHabits extends StatelessWidget {
  const TodayHabits({required this.habits, required this.onChanged, super.key});

  final List<HabitItem> habits;
  final void Function(HabitItem habit, {required bool done}) onChanged;

  @override
  Widget build(BuildContext context) => LayoutBuilder(
    builder: (context, box) {
      // Quatro por linha; com letra grande, menos, para o nome caber.
      final wide = MediaQuery.textScalerOf(context).scale(80);
      final each = max(2, (box.maxWidth - Space.s2 * 2) ~/ max(80, wide));
      final width = (box.maxWidth - Space.s2 * 2) / each;
      return Padding(
        padding: const EdgeInsets.symmetric(horizontal: Space.s2),
        child: Wrap(
          children: [
            for (final habit in habits)
              SizedBox(
                width: width,
                child: _HabitButton(
                  key: ValueKey(habit.id),
                  habit: habit,
                  onTap: () => onChanged(habit, done: !habit.doneToday),
                ),
              ),
          ],
        ),
      );
    },
  );
}

class _HabitButton extends StatelessWidget {
  const _HabitButton({required this.habit, required this.onTap, super.key});

  final HabitItem habit;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    final text = Theme.of(context).textTheme;
    final tone = c.category(habit.colorIndex);
    final marked = habit.days.where((day) => day).length;
    return MergeSemantics(
      child: Semantics(
        checked: habit.doneToday,
        child: InkWell(
          borderRadius: BorderRadius.circular(c.controlRadius),
          onTap: () {
            HapticFeedback.selectionClick().ignore();
            onTap();
          },
          child: Padding(
            padding: const EdgeInsets.symmetric(vertical: Space.s2, horizontal: Space.s1),
            child: Column(
              children: [
                SizedBox.square(
                  dimension: 50,
                  child: TweenAnimationBuilder(
                    tween: Tween<double>(end: min(1, marked / habit.weeklyGoal)),
                    duration: motion(context, 300),
                    builder: (context, share, child) => CustomPaint(
                      painter: _Ring(share: share, track: tone.chip, arc: tone.solid),
                      child: child,
                    ),
                    child: Padding(
                      padding: const EdgeInsets.all(6),
                      child: AnimatedContainer(
                        duration: motion(context),
                        alignment: Alignment.center,
                        decoration: BoxDecoration(
                          shape: BoxShape.circle,
                          color: habit.doneToday ? tone.solid : tone.chip,
                        ),
                        child: habit.doneToday
                            ? StudyIcon(Glyph.check, size: 20, color: c.card)
                            : ExcludeSemantics(
                                child: Text(
                                  '$marked/${habit.weeklyGoal}',
                                  textScaler: TextScaler.noScaling,
                                  style: text.labelSmall!.copyWith(color: tone.solid),
                                ),
                              ),
                      ),
                    ),
                  ),
                ),
                const SizedBox(height: Space.s1),
                Text(
                  habit.title,
                  style: text.labelSmall!.copyWith(color: c.text),
                  textAlign: TextAlign.center,
                  maxLines: 2,
                  overflow: TextOverflow.ellipsis,
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

class _Ring extends CustomPainter {
  const _Ring({required this.share, required this.track, required this.arc});

  final double share;
  final Color track;
  final Color arc;

  @override
  void paint(Canvas canvas, Size size) {
    final box = (Offset.zero & size).deflate(1.5);
    final line = Paint()
      ..style = PaintingStyle.stroke
      ..strokeCap = StrokeCap.round
      ..strokeWidth = 3
      ..color = track;
    canvas.drawOval(box, line);
    if (share > 0) canvas.drawArc(box, -pi / 2, 2 * pi * share, false, line..color = arc);
  }

  @override
  bool shouldRepaint(_Ring old) => old.share != share || old.arc != arc;
}
