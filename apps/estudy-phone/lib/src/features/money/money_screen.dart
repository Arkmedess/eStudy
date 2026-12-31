import 'package:material_ui/material_ui.dart';

import '../../bridge/api/library.dart';
import '../../shared/dates.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/study.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';

/// O mês em dinheiro, com lançamento por frase.
class MoneyScreen extends StatelessWidget {
  const MoneyScreen({required this.study, super.key});

  final Study study;

  @override
  Widget build(BuildContext context) => Loaded(
    study: study,
    load: () => study.core.money(now: study.now),
    builder: (context, money) => StudyPage(
      title: 'Finanças',
      children: [
        QuickAdd(
          hint: 'mercado 35,50',
          label: 'Novo lançamento',
          onSubmit: (line) => attempt(
            context,
            () => study.change((core, now) => core.addMoney(line: line, now: now)),
          ),
        ),
        _month(context, money),
        if (money.dues.isNotEmpty)
          Panel(title: 'A vencer', children: [for (final due in money.dues) _entry(context, due)]),
        if (money.spending.isNotEmpty)
          Panel(
            title: 'Para onde foi',
            children: [for (final item in money.spending) _spending(context, item)],
          ),
        if (money.recent.isNotEmpty)
          Panel(
            title: 'Últimos lançamentos',
            children: [for (final item in money.recent) _entry(context, item, canDelete: true)],
          ),
      ],
    ),
  );

  Widget _month(BuildContext context, MoneyView money) {
    final text = Theme.of(context).textTheme;
    final c = StudyColors.of(context);
    return Panel(
      title: 'Livre neste mês',
      children: [
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: Space.s4),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                reais(money.free),
                style: text.headlineMedium!.copyWith(color: money.free < 0 ? c.danger : c.text),
              ),
              const SizedBox(height: Space.s1),
              Text(
                'entrou ${reais(money.income)} · saiu ${reais(money.out)}',
                style: text.bodySmall,
              ),
            ],
          ),
        ),
      ],
    );
  }

  Widget _spending(BuildContext context, SpendingItem item) {
    final c = StudyColors.of(context);
    final limit = item.limit;
    return ItemRow(
      title: item.name,
      trailing: Text(
        limit == null ? reais(item.spent) : '${reais(item.spent)} de ${reais(limit)}',
        style: Theme.of(context).textTheme.bodySmall,
      ),
      footer: limit == null || limit == 0
          ? null
          : Meter(item.spent / limit, color: item.spent > limit ? c.danger : null),
    );
  }

  Widget _entry(BuildContext context, MoneyItem item, {bool canDelete = false}) {
    final c = StudyColors.of(context);
    final text = Theme.of(context).textTheme;
    return ItemRow(
      key: ValueKey(item.id),
      title: item.title,
      detail: '${item.category} · ${relativeDay(item.daysFromToday, study.clock())}',
      trailing: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Text(
            '${item.income ? '+ ' : ''}${reais(item.cents)}',
            style: text.titleSmall!.copyWith(color: item.income ? c.success : c.text),
          ),
          if (canDelete)
            IconButton(
              tooltip: 'Apagar ${item.title}',
              onPressed: () => _delete(context, item),
              icon: StudyIcon(Glyph.trash, size: 18, color: c.muted),
            ),
        ],
      ),
    );
  }

  Future<void> _delete(BuildContext context, MoneyItem item) async {
    final sure = await confirm(
      context,
      title: 'Apagar este lançamento?',
      hint: '${item.title}, ${reais(item.cents)}',
      action: 'Apagar',
    );
    if (!sure || !context.mounted) return;
    await attempt(
      context,
      () => study.change((core, now) => core.deleteMoney(id: item.id, now: now)),
    );
  }
}
