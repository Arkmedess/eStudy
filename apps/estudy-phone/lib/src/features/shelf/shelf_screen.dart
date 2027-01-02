import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../../bridge/api/library.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/study.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';

/// Livros em leitura, com a página em um toque, e a fila.
class ShelfScreen extends StatelessWidget {
  const ShelfScreen({required this.study, super.key});

  final Study study;

  @override
  Widget build(BuildContext context) => Loaded(
    study: study,
    load: () => study.core.shelf(now: study.now),
    builder: (context, shelf) => StudyPage(
      title: 'Leitura',
      subtitle: _year(shelf),
      children: [
        if (shelf.reading.isEmpty && shelf.waiting.isEmpty)
          const Notice(
            glyph: Glyph.book,
            title: 'Estante vazia',
            hint: 'Cadastre os livros no computador; eles aparecem aqui ao sincronizar.',
          ),
        if (shelf.reading.isNotEmpty)
          Panel(
            title: 'Lendo',
            children: [for (final book in shelf.reading) _reading(context, book)],
          ),
        if (shelf.waiting.isNotEmpty)
          Panel(
            title: 'Na fila',
            children: [
              for (final book in shelf.waiting)
                ItemRow(title: book.title, detail: book.author, leading: _badge(context, book)),
            ],
          ),
      ],
    ),
  );

  static String _year(ShelfView shelf) {
    final read = shelf.finished == 1 ? '1 livro lido' : '${shelf.finished} livros lidos';
    return shelf.goal == 0 ? '$read neste ano' : '$read de ${shelf.goal} neste ano';
  }

  Widget _badge(BuildContext context, BookItem book) =>
      IconBadge(Glyph.book, tone: StudyColors.of(context).category(book.colorIndex));

  Widget _reading(BuildContext context, BookItem book) => ItemRow(
    key: ValueKey(book.id),
    title: book.title,
    detail: [
      book.author,
      if (book.total > 0) '${book.current} de ${book.total} ${book.unit}',
    ].where((part) => part.isNotEmpty).join(' · '),
    leading: _badge(context, book),
    footer: Meter(
      book.percent / 100,
      color: StudyColors.of(context).category(book.colorIndex).solid,
    ),
    trailing: Text('${book.percent}%', style: Theme.of(context).textTheme.bodySmall),
    onTap: () => showSheet<void>(context, (context) => _StopSheet(study: study, book: book)),
  );
}

/// Onde a pessoa parou, com o teclado de números já aberto.
class _StopSheet extends StatefulWidget {
  const _StopSheet({required this.study, required this.book});

  final Study study;
  final BookItem book;

  @override
  State<_StopSheet> createState() => _StopSheetState();
}

class _StopSheetState extends State<_StopSheet> {
  late final _place = TextEditingController(text: '${widget.book.current}')
    ..selection = TextSelection(baseOffset: 0, extentOffset: '${widget.book.current}'.length);

  @override
  void dispose() {
    _place.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    final place = int.tryParse(_place.text);
    if (place == null) return;
    final saved = await attempt(
      context,
      () => widget.study.change(
        (core, now) => core.stopAt(id: widget.book.id, place: place, now: now),
      ),
    );
    if (saved && mounted) Navigator.pop(context);
  }

  @override
  Widget build(BuildContext context) => SheetBody(
    title: widget.book.title,
    children: [
      TextField(
        controller: _place,
        autofocus: true,
        keyboardType: TextInputType.number,
        inputFormatters: [
          FilteringTextInputFormatter.digitsOnly,
          LengthLimitingTextInputFormatter(6),
        ],
        onSubmitted: (_) => _save(),
        decoration: InputDecoration(
          labelText: 'Parei em',
          suffixText: widget.book.total > 0
              ? 'de ${widget.book.total} ${widget.book.unit}'
              : widget.book.unit,
        ),
      ),
      const SizedBox(height: Space.s3),
      FilledButton(onPressed: _save, child: const Text('Guardar')),
    ],
  );
}
