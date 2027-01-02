import 'dart:async';

import 'package:material_ui/material_ui.dart';

import '../../bridge/api/studies.dart';
import '../../shared/dates.dart';
import '../../shared/focus_target.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/study.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';
import 'new_card_sheet.dart';
import 'recall_card.dart';

enum _Part { today, subjects }

/// O que lembrar hoje e as matérias.
class StudiesScreen extends StatefulWidget {
  const StudiesScreen({required this.study, required this.onFocus, super.key});

  final Study study;
  final ValueChanged<FocusTarget?> onFocus;

  @override
  State<StudiesScreen> createState() => _StudiesScreenState();
}

class _StudiesScreenState extends State<StudiesScreen> {
  _Part _part = _Part.today;

  Study get _study => widget.study;

  Future<bool> _change(Future<void> Function(int now) action) =>
      attempt(context, () => _study.change((core, now) => action(now)));

  Future<void> _new(StudiesView view) =>
      showSheet<void>(context, (context) => NewCardSheet(study: _study, subjects: view.subjects));

  @override
  Widget build(BuildContext context) => Loaded(
    study: _study,
    load: () => _study.core.studies(now: _study.now),
    builder: (context, view) => StudyPage(
      title: 'Estudos',
      action: view.subjects.isEmpty
          ? null
          : IconButton(
              tooltip: 'Novo cartão',
              onPressed: () => _new(view),
              icon: const StudyIcon(Glyph.plus),
            ),
      children: [
        Segments<_Part>(
          options: const {_Part.today: 'Para hoje', _Part.subjects: 'Matérias'},
          selected: _part,
          onSelected: (part) => setState(() => _part = part),
        ),
        ...switch (_part) {
          _Part.today => _today(view),
          _Part.subjects => _subjects(context, view),
        },
      ],
    ),
  );

  List<Widget> _today(StudiesView view) => [
    if (view.cards.firstOrNull case final card?)
      RecallCard(
        key: ValueKey(card.id),
        item: card,
        left: view.cards.length,
        onRated: (recall) =>
            _change((now) => _study.core.rateCard(id: card.id, recall: recall, now: now)),
      )
    else
      Panel(
        title: 'Cartões',
        children: [
          PanelText(
            view.subjects.isEmpty
                ? 'Crie uma matéria e guarde perguntas para lembrar aos poucos.'
                : 'Nenhum para hoje. Toque em + para criar.',
          ),
        ],
      ),
    if (view.reviews.isNotEmpty)
      Panel(
        title: 'Revisões',
        trailing: '${view.reviews.length} hoje',
        children: [
          for (final review in view.reviews)
            ItemRow(
              key: ValueKey(review.id),
              title: review.front,
              detail: review.subject,
              leading: IconBadge(
                Glyph.study,
                tone: StudyColors.of(context).category(review.colorIndex),
              ),
              onTap: () => unawaited(_rate(review)),
            ),
        ],
      ),
    Panel(
      title: 'Semana',
      trailing: duration(view.week.fold(0, (sum, day) => sum + day)),
      children: [WeekBars(minutes: view.week, today: view.todayIndex)],
    ),
  ];

  Future<void> _rate(RecallItem review) async {
    final recall = await showSheet<Recall>(
      context,
      (context) => SheetBody(
        title: review.front,
        hint: 'Depois de rever, quanto você lembrou?',
        children: [
          RecallButtons(
            nextDays: review.nextDays,
            onRated: (recall) => Navigator.pop(context, recall),
          ),
        ],
      ),
    );
    if (recall == null || !mounted) return;
    await _change((now) => _study.core.rateReview(id: review.id, recall: recall, now: now));
  }

  List<Widget> _subjects(BuildContext context, StudiesView view) => [
    QuickAdd(
      hint: 'Nova matéria',
      onSubmit: (name) => _change((now) => _study.core.addSubject(name: name, now: now)),
    ),
    if (view.subjects.isEmpty)
      const Notice(
        glyph: Glyph.study,
        title: 'Sem matérias ainda',
        hint: 'Escreva acima o nome da primeira.',
      )
    else
      Panel(children: [for (final subject in view.subjects) _subject(context, subject)]),
  ];

  Widget _subject(BuildContext context, SubjectItem subject) {
    final tone = StudyColors.of(context).category(subject.colorIndex);
    final exam = switch (subject.examInDays) {
      final days? when days >= 0 => 'prova ${relativeDay(days, _study.clock())}',
      _ => null,
    };
    final cards = switch (subject.cards) {
      0 => null,
      1 => '1 cartão',
      final n => '$n cartões',
    };
    final minutes = subject.targetMinutes == 0
        ? null
        : '${duration(subject.doneMinutes)} de ${duration(subject.targetMinutes)}';
    return ItemRow(
      key: ValueKey(subject.id),
      title: subject.name,
      detail: [?minutes, ?cards, ?exam].join(' · '),
      leading: IconBadge(Glyph.study, tone: tone),
      footer: subject.targetMinutes == 0
          ? null
          : Meter(subject.doneMinutes / subject.targetMinutes, color: tone.solid),
      trailing: IconButton(
        tooltip: 'Focar em ${subject.name}',
        onPressed: () => widget.onFocus(FocusTarget.subject(subject.id, subject.name)),
        icon: StudyIcon(Glyph.play, size: 18, color: StudyColors.of(context).accent),
      ),
    );
  }
}
