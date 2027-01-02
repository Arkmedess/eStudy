import 'package:material_ui/material_ui.dart';

import '../../bridge/api.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/study.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';

/// Hábitos com a semana e o toque de hoje.
class HabitsScreen extends StatefulWidget {
  const HabitsScreen({required this.study, super.key});

  final Study study;

  @override
  State<HabitsScreen> createState() => _HabitsScreenState();
}

class _HabitsScreenState extends State<HabitsScreen> {
  int _goal = 7;

  Study get _study => widget.study;

  @override
  Widget build(BuildContext context) => Loaded(
    study: _study,
    load: () => _study.core.habits(now: _study.now),
    builder: (context, habits) => StudyPage(
      title: 'Hábitos',
      children: [
        QuickAdd(
          hint: 'Novo hábito',
          onSubmit: (title) => attempt(
            context,
            () => _study.change(
              (core, now) => core.addHabit(
                title: title,
                weeklyGoal: _goal,
                colorIndex: habits.length,
                now: now,
              ),
            ),
          ),
          options: Choices<int>(
            options: const {7: 'Todo dia', 5: '5 vezes', 3: '3 vezes', 1: '1 vez'},
            selected: _goal,
            onSelected: (goal) => setState(() => _goal = goal),
          ),
        ),
        if (habits.isEmpty)
          const Notice(
            glyph: Glyph.habits,
            title: 'Comece por um',
            hint: 'Um hábito pequeno, que caiba no seu dia.',
          )
        else
          Panel(
            title: 'Esta semana',
            children: [
              for (final habit in habits)
                CheckRow(
                  key: ValueKey(habit.id),
                  title: habit.title,
                  done: habit.doneToday,
                  strike: false,
                  tone: StudyColors.of(context).category(habit.colorIndex),
                  footer: _WeekDots(habit),
                  onChanged: (done) => attempt(
                    context,
                    () => _study.change(
                      (core, now) => core.markHabit(id: habit.id, done: done, now: now),
                    ),
                  ),
                ),
            ],
          ),
      ],
    ),
  );
}

/// Letras da semana, cheias nos dias marcados, e a conta da meta.
class _WeekDots extends StatelessWidget {
  const _WeekDots(this.habit);

  final HabitItem habit;

  static const _letters = ['S', 'T', 'Q', 'Q', 'S', 'S', 'D'];

  @override
  Widget build(BuildContext context) {
    final style = Theme.of(context).textTheme.labelSmall!;
    final tone = StudyColors.of(context).category(habit.colorIndex);
    final done = habit.days.where((day) => day).length;
    return Padding(
      padding: const EdgeInsets.only(top: Space.s1),
      child: Wrap(
        spacing: Space.s1,
        runSpacing: Space.s1,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: [
          for (var day = 0; day < _letters.length; day++)
            ExcludeSemantics(
              child: DecoratedBox(
                decoration: BoxDecoration(
                  shape: BoxShape.circle,
                  color: habit.days[day] ? tone.chip : null,
                  border: day == habit.todayIndex ? Border.all(color: tone.solid) : null,
                ),
                child: ConstrainedBox(
                  constraints: const BoxConstraints(minWidth: 22, minHeight: 22),
                  child: Center(
                    widthFactor: 1,
                    heightFactor: 1,
                    child: Text(
                      _letters[day],
                      style: habit.days[day] ? style.copyWith(color: tone.solid) : style,
                    ),
                  ),
                ),
              ),
            ),
          const SizedBox(width: Space.s1),
          Text('$done de ${habit.weeklyGoal}', style: style),
        ],
      ),
    );
  }
}
