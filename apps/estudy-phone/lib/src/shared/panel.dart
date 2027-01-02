import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../theme/icons.dart';
import '../theme/tokens.dart';
import 'journal.dart';

/// Duração de um movimento curto, ou nenhuma para quem desligou animações no Android.
Duration motion(BuildContext context, [int milliseconds = 180]) =>
    MediaQuery.disableAnimationsOf(context) ? Duration.zero : Duration(milliseconds: milliseconds);

/// Abre uma tela por cima das abas.
///
/// `name` é o nome dela no registro.
Future<void> openPage(BuildContext context, String name, Widget page) {
  Journal.screen(name);
  return Navigator.push<void>(
    context,
    MaterialPageRoute(
      builder: (context) => Scaffold(body: SafeArea(bottom: false, child: page)),
    ),
  );
}

/// Página que rola, com o título em serifa; aberta por cima de outra, tem a seta de voltar.
class StudyPage extends StatelessWidget {
  const StudyPage({
    required this.title,
    required this.children,
    this.subtitle,
    this.action,
    super.key,
  });

  final String title;
  final String? subtitle;

  /// Botão à direita do título.
  final Widget? action;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final canPop = ModalRoute.of(context)?.canPop ?? false;
    return ListView(
      padding: const EdgeInsets.fromLTRB(Space.s4, Space.s4, Space.s4, Space.s6),
      children: [
        Row(
          children: [
            Expanded(
              // A seta alinha com o texto da página, e o toque continua com 48dp.
              child: Transform.translate(
                offset: Offset(canPop ? -Space.s3 : 0, 0),
                child: Row(
                  children: [
                    if (canPop)
                      IconButton(
                        tooltip: 'Voltar',
                        onPressed: () => Navigator.maybePop(context),
                        icon: const StudyIcon(Glyph.back),
                      ),
                    Expanded(
                      child: Semantics(
                        header: true,
                        child: Text(title, style: text.headlineMedium),
                      ),
                    ),
                  ],
                ),
              ),
            ),
            ?action,
          ],
        ),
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

/// Cartão com a altura do conteúdo; com `onOpen`, o título leva a outra tela.
class Panel extends StatelessWidget {
  const Panel({required this.children, this.title, this.trailing, this.onOpen, super.key});

  final String? title;
  final String? trailing;
  final VoidCallback? onOpen;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.only(bottom: Space.s3),
    // Material, e não só a cor: o toque nas linhas aparece por cima dele.
    child: Material(
      color: StudyColors.of(context).card,
      borderRadius: BorderRadius.circular(StudyColors.of(context).cardRadius),
      clipBehavior: Clip.antiAlias,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          if (title case final title?)
            _PanelTitle(title, trailing: trailing, onOpen: onOpen)
          else
            const SizedBox(height: Space.s2),
          ...children,
          const SizedBox(height: Space.s2),
        ],
      ),
    ),
  );
}

class _PanelTitle extends StatelessWidget {
  const _PanelTitle(this.title, {this.trailing, this.onOpen});

  final String title;
  final String? trailing;
  final VoidCallback? onOpen;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final row = Row(
      children: [
        Expanded(child: Text(title, style: text.titleSmall)),
        if (trailing case final trailing?) Text(trailing, style: text.bodySmall),
        if (onOpen != null) ...[
          const SizedBox(width: Space.s1),
          StudyIcon(Glyph.next, size: 16, color: StudyColors.of(context).muted),
        ],
      ],
    );
    if (onOpen == null) {
      return Semantics(
        header: true,
        child: Padding(
          padding: const EdgeInsets.fromLTRB(Space.s4, Space.s3, Space.s4, Space.s1),
          child: row,
        ),
      );
    }
    return Semantics(
      button: true,
      child: InkWell(
        onTap: onOpen,
        child: Container(
          constraints: const BoxConstraints(minHeight: Space.touch),
          padding: const EdgeInsets.symmetric(horizontal: Space.s4, vertical: Space.s2),
          child: row,
        ),
      ),
    );
  }
}

/// Peças lado a lado, com a mesma altura na linha; menos por linha quando a letra cresce.
class TileGrid extends StatelessWidget {
  const TileGrid({required this.least, required this.children, this.most = 5, super.key});

  /// Menor largura de cada peça com a letra no tamanho normal.
  final double least;
  final int most;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) => LayoutBuilder(
    builder: (context, box) {
      final width = MediaQuery.textScalerOf(context).scale(least);
      final across = ((box.maxWidth + Space.s2) ~/ (width + Space.s2)).clamp(1, most);
      return Column(
        spacing: Space.s2,
        children: [
          for (var first = 0; first < children.length; first += across)
            IntrinsicHeight(
              child: Row(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                spacing: Space.s2,
                children: [
                  for (var n = first; n < first + across; n++)
                    Expanded(child: n < children.length ? children[n] : const SizedBox()),
                ],
              ),
            ),
        ],
      );
    },
  );
}

/// Cartão que se toca inteiro.
class TapCard extends StatelessWidget {
  const TapCard({required this.child, required this.onTap, this.color, this.border, super.key});

  final Widget child;
  final VoidCallback onTap;
  final Color? color;

  /// Cor do contorno, quando há um.
  final Color? border;

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    return MergeSemantics(
      child: Semantics(
        button: true,
        child: Material(
          color: color ?? c.card,
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(c.cardRadius),
            side: switch (border) {
              final border? => BorderSide(color: border, width: 1.5),
              null => BorderSide.none,
            },
          ),
          clipBehavior: Clip.antiAlias,
          child: InkWell(onTap: onTap, child: child),
        ),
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
  const Notice({required this.title, required this.hint, this.glyph, this.action, super.key});

  /// Do que é a lista que está vazia.
  final Glyph? glyph;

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
          if (glyph case final glyph?) ...[
            IconBadge(glyph, tone: StudyColors.of(context).category(0), size: 56),
            const SizedBox(height: Space.s3),
          ],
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
          onTap: () {
            HapticFeedback.selectionClick().ignore();
            onChanged(!done);
          },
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
  Widget build(BuildContext context) => AnimatedContainer(
    duration: motion(context),
    width: 24,
    height: 24,
    alignment: Alignment.center,
    decoration: BoxDecoration(
      shape: BoxShape.circle,
      color: done ? color : color.withValues(alpha: 0),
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
    final radius = BorderRadius.circular(c.controlRadius);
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
  const QuickAdd({required this.hint, required this.onSubmit, this.label, this.options, super.key});

  final String hint;

  /// Nome do campo quando a dica é só um exemplo.
  final String? label;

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
                labelText: widget.label,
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

/// Figura redonda com ícone, na cor da categoria.
class IconBadge extends StatelessWidget {
  const IconBadge(this.glyph, {required this.tone, this.size = 38, super.key});

  final Glyph glyph;
  final CategoryTone tone;
  final double size;

  @override
  Widget build(BuildContext context) => Container(
    width: size,
    height: size,
    alignment: Alignment.center,
    decoration: BoxDecoration(
      color: tone.chip,
      borderRadius: BorderRadius.circular(StudyColors.of(context).controlRadius),
    ),
    child: StudyIcon(glyph, size: size * 0.55, color: tone.solid),
  );
}

/// Linha de um [Panel]: figura, título, detalhe e o que houver à direita.
class ItemRow extends StatelessWidget {
  const ItemRow({
    required this.title,
    this.detail,
    this.leading,
    this.trailing,
    this.footer,
    this.onTap,
    super.key,
  });

  final String title;
  final String? detail;
  final Widget? leading;
  final Widget? trailing;
  final Widget? footer;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final row = Container(
      constraints: const BoxConstraints(minHeight: Space.touch),
      padding: const EdgeInsets.symmetric(horizontal: Space.s4, vertical: 6),
      child: Row(
        children: [
          if (leading case final leading?) ...[leading, const SizedBox(width: Space.s3)],
          Expanded(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(title, style: text.bodyLarge, maxLines: 3, overflow: TextOverflow.ellipsis),
                if (detail case final detail? when detail.isNotEmpty)
                  Text(detail, style: text.bodySmall),
                if (footer case final footer?) ...[const SizedBox(height: 6), footer],
              ],
            ),
          ),
          if (trailing case final trailing?) ...[const SizedBox(width: Space.s2), trailing],
        ],
      ),
    );
    if (onTap == null) return row;
    return MergeSemantics(
      child: Semantics(
        button: true,
        child: InkWell(onTap: onTap, child: row),
      ),
    );
  }
}

/// Barra de andamento, de 0 a 1.
class Meter extends StatelessWidget {
  const Meter(this.value, {this.color, super.key});

  final double value;
  final Color? color;

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    return ExcludeSemantics(
      child: ClipRRect(
        borderRadius: BorderRadius.circular(4),
        child: SizedBox(
          height: 6,
          child: ColoredBox(
            color: c.border,
            child: FractionallySizedBox(
              alignment: Alignment.centerLeft,
              widthFactor: value.clamp(0, 1),
              child: ColoredBox(color: color ?? c.vivid),
            ),
          ),
        ),
      ),
    );
  }
}

/// Minutos de cada dia da semana, de segunda a domingo.
class WeekBars extends StatelessWidget {
  const WeekBars({required this.minutes, required this.today, super.key});

  final List<int> minutes;
  final int today;

  static const _letters = ['S', 'T', 'Q', 'Q', 'S', 'S', 'D'];
  static const _height = 52.0;

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    final text = Theme.of(context).textTheme;
    final most = minutes.fold(1, (most, day) => day > most ? day : most);
    return Semantics(
      label: 'Minutos por dia, de segunda a domingo: ${minutes.join(', ')}',
      excludeSemantics: true,
      child: Padding(
        padding: const EdgeInsets.fromLTRB(Space.s4, Space.s2, Space.s4, Space.s1),
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.end,
          spacing: Space.s2,
          children: [
            for (var day = 0; day < minutes.length; day++)
              Expanded(
                child: Column(
                  children: [
                    AnimatedContainer(
                      duration: motion(context, 260),
                      height: minutes[day] == 0 ? 3 : 6 + (_height - 6) * minutes[day] / most,
                      decoration: BoxDecoration(
                        color: minutes[day] == 0 ? c.border : (day == today ? c.accent : c.vivid),
                        borderRadius: BorderRadius.circular(4),
                      ),
                    ),
                    const SizedBox(height: Space.s1),
                    Text(
                      _letters[day],
                      style: text.labelSmall!.copyWith(color: day == today ? c.text : c.muted),
                    ),
                  ],
                ),
              ),
          ],
        ),
      ),
    );
  }
}

/// Poucas opções lado a lado, com a escolhida em destaque.
class Segments<T> extends StatelessWidget {
  const Segments({
    required this.options,
    required this.selected,
    required this.onSelected,
    super.key,
  });

  final Map<T, String> options;
  final T selected;
  final ValueChanged<T> onSelected;

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    final text = Theme.of(context).textTheme;
    return Container(
      margin: const EdgeInsets.only(bottom: Space.s3),
      padding: const EdgeInsets.all(3),
      decoration: BoxDecoration(color: c.panel, borderRadius: BorderRadius.circular(c.cardRadius)),
      child: Row(
        children: [
          for (final MapEntry(:key, :value) in options.entries)
            Expanded(
              child: Semantics(
                button: true,
                selected: key == selected,
                child: GestureDetector(
                  behavior: HitTestBehavior.opaque,
                  onTap: () {
                    if (key == selected) return;
                    HapticFeedback.selectionClick().ignore();
                    onSelected(key);
                  },
                  child: AnimatedContainer(
                    duration: motion(context),
                    constraints: const BoxConstraints(minHeight: Space.touch),
                    alignment: Alignment.center,
                    decoration: BoxDecoration(
                      color: key == selected ? c.card : c.card.withValues(alpha: 0),
                      borderRadius: BorderRadius.circular(c.cardRadius - 3),
                    ),
                    child: Text(
                      value,
                      textAlign: TextAlign.center,
                      style: text.titleSmall!.copyWith(color: key == selected ? c.text : c.muted),
                    ),
                  ),
                ),
              ),
            ),
        ],
      ),
    );
  }
}

/// Folha que sobe de baixo, acima do teclado.
Future<T?> showSheet<T>(BuildContext context, WidgetBuilder builder) => showModalBottomSheet<T>(
  context: context,
  isScrollControlled: true,
  useSafeArea: true,
  builder: (context) => Padding(
    padding: EdgeInsets.only(bottom: MediaQuery.viewInsetsOf(context).bottom),
    child: ConstrainedBox(
      constraints: BoxConstraints(maxHeight: MediaQuery.sizeOf(context).height * 0.75),
      child: SafeArea(top: false, child: builder(context)),
    ),
  ),
);

/// Conteúdo de uma folha: título e linhas que rolam se não couberem.
class SheetBody extends StatelessWidget {
  const SheetBody({required this.title, required this.children, this.hint, super.key});

  final String title;
  final String? hint;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    return SingleChildScrollView(
      padding: const EdgeInsets.fromLTRB(Space.s4, Space.s5, Space.s4, Space.s4),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Semantics(header: true, child: Text(title, style: text.titleLarge)),
          if (hint case final hint?) ...[
            const SizedBox(height: Space.s1),
            Text(hint, style: text.bodySmall),
          ],
          const SizedBox(height: Space.s3),
          ...children,
        ],
      ),
    );
  }
}

/// Pergunta antes de algo que não volta sozinho.
Future<bool> confirm(
  BuildContext context, {
  required String title,
  required String hint,
  required String action,
}) async =>
    await showSheet<bool>(
      context,
      (context) => SheetBody(
        title: title,
        hint: hint,
        children: [
          FilledButton(onPressed: () => Navigator.pop(context, true), child: Text(action)),
          const SizedBox(height: Space.s1),
          TextButton(onPressed: () => Navigator.pop(context, false), child: const Text('Cancelar')),
        ],
      ),
    ) ??
    false;

/// Aviso curto no pé da tela.
void tell(BuildContext context, String message) => ScaffoldMessenger.of(context)
  ..hideCurrentSnackBar()
  ..showSnackBar(SnackBar(content: Text(message)));
