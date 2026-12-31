import 'package:material_ui/material_ui.dart';

import '../theme/icons.dart';
import '../theme/tokens.dart';

/// Página que rola, com o título em serifa.
class StudyPage extends StatelessWidget {
  const StudyPage({required this.title, required this.children, this.subtitle, super.key});

  final String title;
  final String? subtitle;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    return ListView(
      padding: const EdgeInsets.fromLTRB(Space.s4, Space.s4, Space.s4, Space.s6),
      children: [
        Semantics(header: true, child: Text(title, style: text.headlineMedium)),
        if (subtitle case final subtitle?) ...[
          const SizedBox(height: Space.s1),
          Text(subtitle, style: text.bodySmall),
        ],
        const SizedBox(height: Space.s4),
        ...children,
      ],
    );
  }
}

/// Cartão com título; tem a altura do conteúdo.
class Panel extends StatelessWidget {
  const Panel({required this.title, required this.children, this.trailing, super.key});

  final String title;
  final String? trailing;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    return Container(
      margin: const EdgeInsets.only(bottom: Space.s3),
      padding: const EdgeInsets.symmetric(vertical: Space.s3),
      decoration: BoxDecoration(
        color: StudyColors.of(context).card,
        borderRadius: BorderRadius.circular(Radii.card),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: Space.s4),
            child: Row(
              children: [
                Expanded(
                  child: Semantics(header: true, child: Text(title, style: text.titleSmall)),
                ),
                if (trailing case final trailing?) Text(trailing, style: text.bodySmall),
              ],
            ),
          ),
          const SizedBox(height: Space.s1),
          ...children,
        ],
      ),
    );
  }
}

/// Linha de texto dentro de um [Panel].
class PanelText extends StatelessWidget {
  const PanelText(this.message, {super.key});

  final String message;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(Space.s4, Space.s1, Space.s4, Space.s1),
    child: Text(message, style: Theme.of(context).textTheme.bodySmall),
  );
}

/// Recado curto de lista vazia ou erro, com uma ação opcional.
class Notice extends StatelessWidget {
  const Notice({required this.title, required this.hint, this.action, super.key});

  final String title;
  final String hint;
  final Widget? action;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: Space.s4, vertical: Space.s6),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Text(title, style: text.titleLarge, textAlign: TextAlign.center),
          const SizedBox(height: Space.s1),
          Text(hint, style: text.bodySmall, textAlign: TextAlign.center),
          if (action case final action?) ...[const SizedBox(height: Space.s4), action],
        ],
      ),
    );
  }
}

/// Linha que marca e desmarca um item; a linha inteira é a área de toque.
class CheckRow extends StatelessWidget {
  const CheckRow({
    required this.title,
    required this.done,
    required this.onChanged,
    this.detail,
    this.tone,
    this.strike = true,
    this.footer,
    super.key,
  });

  final String title;
  final bool done;
  final ValueChanged<bool> onChanged;
  final String? detail;
  final CategoryTone? tone;

  /// Tarefa feita sai riscada; hábito não, porque volta amanhã.
  final bool strike;
  final Widget? footer;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final c = StudyColors.of(context);
    final faded = done && strike;
    return MergeSemantics(
      child: Semantics(
        checked: done,
        child: InkWell(
          onTap: () => onChanged(!done),
          child: ConstrainedBox(
            constraints: const BoxConstraints(minHeight: Space.touch),
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: Space.s4, vertical: Space.s2),
              child: Row(
                children: [
                  _CheckMark(done: done, color: tone?.solid ?? c.accent, ink: c.card),
                  const SizedBox(width: Space.s3),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          title,
                          style: text.bodyLarge!.copyWith(
                            color: faded ? c.muted : c.text,
                            decoration: faded ? TextDecoration.lineThrough : null,
                          ),
                        ),
                        ?footer,
                      ],
                    ),
                  ),
                  if (detail case final detail?) ...[
                    const SizedBox(width: Space.s2),
                    Text(detail, style: text.bodySmall),
                  ],
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

class _CheckMark extends StatelessWidget {
  const _CheckMark({required this.done, required this.color, required this.ink});

  final bool done;
  final Color color;
  final Color ink;

  @override
  Widget build(BuildContext context) => Container(
    width: 24,
    height: 24,
    alignment: Alignment.center,
    decoration: BoxDecoration(
      shape: BoxShape.circle,
      color: done ? color : null,
      border: Border.all(color: color, width: 1.75),
    ),
    child: done ? StudyIcon(Glyph.check, size: 15, color: ink) : null,
  );
}

/// Uma escolha entre poucas, em fichas de 48dp de toque.
class Choices<T> extends StatelessWidget {
  const Choices({
    required this.options,
    required this.selected,
    required this.onSelected,
    super.key,
  });

  final Map<T, String> options;
  final T selected;
  final ValueChanged<T> onSelected;

  @override
  Widget build(BuildContext context) => Wrap(
    spacing: Space.s2,
    children: [
      for (final MapEntry(:key, :value) in options.entries)
        _Choice(label: value, selected: key == selected, onTap: () => onSelected(key)),
    ],
  );
}

class _Choice extends StatelessWidget {
  const _Choice({required this.label, required this.selected, required this.onTap});

  final String label;
  final bool selected;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    final radius = BorderRadius.circular(Radii.control);
    return Semantics(
      button: true,
      selected: selected,
      child: InkWell(
        onTap: onTap,
        borderRadius: radius,
        child: ConstrainedBox(
          constraints: const BoxConstraints(minHeight: Space.touch, minWidth: Space.touch),
          child: Center(
            widthFactor: 1,
            heightFactor: 1,
            child: Ink(
              padding: const EdgeInsets.symmetric(horizontal: 14, vertical: Space.s2),
              decoration: BoxDecoration(color: selected ? c.accent : c.card, borderRadius: radius),
              child: Text(
                label,
                style: Theme.of(context).textTheme.titleSmall!
                    .copyWith(color: selected ? c.onAccent : c.text),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// Campo de uma linha que cria um item; as opções só aparecem enquanto se escreve.
class QuickAdd extends StatefulWidget {
  const QuickAdd({required this.hint, required this.onSubmit, this.options, super.key});

  final String hint;

  /// Grava e diz se deu certo; o texto só é limpo quando dá.
  final Future<bool> Function(String text) onSubmit;
  final Widget? options;

  @override
  State<QuickAdd> createState() => _QuickAddState();
}

class _QuickAddState extends State<QuickAdd> {
  final _text = TextEditingController();
  final _focus = FocusNode();
  bool _saving = false;

  @override
  void dispose() {
    _text.dispose();
    _focus.dispose();
    super.dispose();
  }

  Future<void> _submit() async {
    if (_saving || _text.text.trim().isEmpty) return;
    setState(() => _saving = true);
    final saved = await widget.onSubmit(_text.text);
    if (!mounted) return;
    setState(() => _saving = false);
    if (saved) _text.clear();
    // Continua no campo: quem cria uma costuma criar a próxima.
    _focus.requestFocus();
  }

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: Listenable.merge([_text, _focus]),
    builder: (context, _) {
      final writing = _focus.hasFocus || _text.text.isNotEmpty;
      return Padding(
        padding: const EdgeInsets.only(bottom: Space.s3),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            TextField(
              controller: _text,
              focusNode: _focus,
              textCapitalization: TextCapitalization.sentences,
              textInputAction: TextInputAction.done,
              onEditingComplete: _submit,
              decoration: InputDecoration(
                hintText: widget.hint,
                suffixIcon: IconButton(
                  tooltip: 'Adicionar',
                  onPressed: _saving ? null : (writing ? _submit : _focus.requestFocus),
                  icon: StudyIcon(Glyph.plus, color: StudyColors.of(context).accent),
                ),
              ),
            ),
            if (writing && widget.options != null) widget.options!,
          ],
        ),
      );
    },
  );
}
