import 'package:material_ui/material_ui.dart';

import '../../bridge/api/studies.dart';
import '../../shared/panel.dart';
import '../../theme/tokens.dart';

/// Um cartão: pergunta, resposta ao tocar e quanto a pessoa lembrou.
class RecallCard extends StatefulWidget {
  const RecallCard({required this.item, required this.left, required this.onRated, super.key});

  final RecallItem item;

  /// Quantos faltam hoje, contando este.
  final int left;
  final Future<bool> Function(Recall recall) onRated;

  @override
  State<RecallCard> createState() => _RecallCardState();
}

class _RecallCardState extends State<RecallCard> {
  bool _open = false;
  bool _saving = false;

  Future<void> _rate(Recall recall) async {
    if (_saving) return;
    _saving = true;
    await widget.onRated(recall);
    _saving = false;
  }

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final item = widget.item;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Panel(
          title: item.subject,
          trailing: widget.left == 1 ? 'último de hoje' : 'faltam ${widget.left}',
          children: [
            InkWell(
              onTap: _open ? null : () => setState(() => _open = true),
              child: Container(
                constraints: const BoxConstraints(minHeight: 140),
                padding: const EdgeInsets.all(Space.s4),
                child: AnimatedSize(
                  duration: motion(context),
                  alignment: Alignment.topCenter,
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: [
                      Text(item.front, style: text.titleLarge),
                      if (_open) ...[
                        const Divider(height: Space.s8),
                        Text(item.back, style: text.bodyLarge),
                      ],
                    ],
                  ),
                ),
              ),
            ),
          ],
        ),
        if (_open)
          RecallButtons(nextDays: item.nextDays, onRated: _rate)
        else
          FilledButton(
            onPressed: () => setState(() => _open = true),
            child: const Text('Mostrar resposta'),
          ),
        const SizedBox(height: Space.s3),
      ],
    );
  }
}

/// As quatro respostas, cada uma com o dia em que o assunto volta.
class RecallButtons extends StatelessWidget {
  const RecallButtons({required this.nextDays, required this.onRated, super.key});

  final List<int> nextDays;
  final ValueChanged<Recall> onRated;

  /// Resposta, nome e posição da cor na paleta.
  static const _answers = [
    (Recall.again, 'De novo', 6),
    (Recall.hard, 'Difícil', 3),
    (Recall.good, 'Bom', 0),
    (Recall.easy, 'Fácil', 2),
  ];

  @override
  Widget build(BuildContext context) => LayoutBuilder(
    builder: (context, box) {
      final large = MediaQuery.textScalerOf(context).scale(1) > 1.3;
      final each = large ? 2 : 4;
      final width = (box.maxWidth - Space.s2 * (each - 1)) / each;
      return Wrap(
        spacing: Space.s2,
        runSpacing: Space.s2,
        children: [
          for (final (recall, label, color) in _answers)
            SizedBox(width: width, child: _button(context, recall, label, color)),
        ],
      );
    },
  );

  Widget _button(BuildContext context, Recall recall, String label, int color) {
    final c = StudyColors.of(context);
    final tone = c.category(color);
    final text = Theme.of(context).textTheme;
    return Material(
      color: tone.chip,
      borderRadius: BorderRadius.circular(c.controlRadius),
      clipBehavior: Clip.antiAlias,
      child: Semantics(
        button: true,
        child: InkWell(
          onTap: () => onRated(recall),
          child: Container(
            constraints: const BoxConstraints(minHeight: 54),
            padding: const EdgeInsets.symmetric(vertical: Space.s2, horizontal: 2),
            child: Column(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                Text(label, style: text.titleSmall!.copyWith(color: tone.solid)),
                Text(
                  _back(nextDays[recall.index]),
                  style: text.labelSmall!.copyWith(color: tone.solid),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }

  static String _back(int days) => switch (days) {
    0 => 'hoje',
    1 => '1 dia',
    _ => '$days dias',
  };
}
