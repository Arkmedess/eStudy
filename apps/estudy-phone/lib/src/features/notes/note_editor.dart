import 'package:material_ui/material_ui.dart';

import '../../bridge/api/library.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/study.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';

/// Escreve uma anotação; voltar já guarda.
class NoteEditor extends StatefulWidget {
  const NoteEditor({required this.study, this.note, super.key});

  final Study study;
  final NoteItem? note;

  @override
  State<NoteEditor> createState() => _NoteEditorState();
}

class _NoteEditorState extends State<NoteEditor> with WidgetsBindingObserver {
  late final _title = TextEditingController(text: widget.note?.title);
  late final _body = TextEditingController(text: widget.note?.body);
  bool _leaving = false;

  /// O que já está no banco; nota nova ganha `id` na primeira gravação.
  late String? _id = widget.note?.id;
  late (String, String) _kept;

  bool get _changed => (_title.text, _body.text) != _kept;

  @override
  void initState() {
    super.initState();
    _kept = (_title.text, _body.text);
    WidgetsBinding.instance.addObserver(this);
  }

  /// Em segundo plano o Android pode encerrar o app sem avisar.
  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.paused && !_leaving) _save().ignore();
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    _title.dispose();
    _body.dispose();
    super.dispose();
  }

  /// Sem título, a primeira linha do texto serve.
  String get _name {
    final title = _title.text.trim();
    if (title.isNotEmpty) return title;
    final line = _body.text.trim().split('\n').first;
    return line.length > 60 ? line.substring(0, 60) : line;
  }

  Future<void>? _saving;

  /// Uma gravação por vez: duas da mesma nota nova criariam duas notas.
  Future<void> _save() async {
    await _saving;
    if (!_changed || _name.isEmpty) return;
    final text = (_title.text, _body.text);
    final saving = widget.study.change((core, now) async {
      _id = await core.saveNote(
        id: _id,
        title: _name,
        body: text.$2,
        tags: widget.note?.tags ?? const [],
        now: now,
      );
    });
    _saving = saving.then((_) {}, onError: (_) {});
    await saving;
    _kept = text;
  }

  Future<void> _leave() async {
    if (_leaving) return;
    _leaving = true;
    final saved = await attempt(context, _save);
    _leaving = false;
    if (saved && mounted) Navigator.pop(context);
  }

  Future<void> _delete(NoteItem note) async {
    final sure = await confirm(
      context,
      title: 'Apagar esta anotação?',
      hint: note.title,
      action: 'Apagar',
    );
    if (!sure || !mounted) return;
    final gone = await attempt(
      context,
      () => widget.study.change((core, now) => core.deleteNote(id: note.id, now: now)),
    );
    if (gone && mounted) Navigator.pop(context);
  }

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    const bare = InputDecoration(
      filled: false,
      border: InputBorder.none,
      enabledBorder: InputBorder.none,
      focusedBorder: InputBorder.none,
      contentPadding: EdgeInsets.symmetric(vertical: Space.s2),
    );
    return PopScope(
      canPop: false,
      onPopInvokedWithResult: (popped, _) {
        if (!popped) _leave().ignore();
      },
      child: Padding(
        padding: const EdgeInsets.all(Space.s4),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Row(
              children: [
                IconButton(
                  tooltip: 'Guardar e voltar',
                  onPressed: _leave,
                  icon: const StudyIcon(Glyph.back),
                ),
                const Spacer(),
                if (widget.note case final note?)
                  IconButton(
                    tooltip: 'Apagar',
                    onPressed: () => _delete(note),
                    icon: StudyIcon(Glyph.trash, size: 20, color: StudyColors.of(context).muted),
                  ),
              ],
            ),
            TextField(
              controller: _title,
              autofocus: widget.note == null,
              textCapitalization: TextCapitalization.sentences,
              textInputAction: TextInputAction.next,
              style: text.headlineMedium,
              decoration: bare.copyWith(hintText: 'Título', hintStyle: text.headlineMedium),
            ),
            Expanded(
              child: TextField(
                controller: _body,
                textCapitalization: TextCapitalization.sentences,
                maxLines: null,
                expands: true,
                textAlignVertical: TextAlignVertical.top,
                style: text.bodyLarge,
                decoration: bare.copyWith(hintText: 'Escreva aqui'),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
