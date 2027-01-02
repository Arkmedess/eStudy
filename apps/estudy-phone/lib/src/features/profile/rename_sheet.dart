import 'package:material_ui/material_ui.dart';

import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/study.dart';
import '../../theme/tokens.dart';

/// Troca o nome da pessoa.
class RenameSheet extends StatefulWidget {
  const RenameSheet({required this.study, required this.name, super.key});

  final Study study;
  final String name;

  @override
  State<RenameSheet> createState() => _RenameSheetState();
}

class _RenameSheetState extends State<RenameSheet> {
  late final _text = TextEditingController(text: widget.name);
  bool _busy = false;

  @override
  void dispose() {
    _text.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    final name = _text.text.trim();
    if (_busy || name.isEmpty) return;
    setState(() => _busy = true);
    final navigator = Navigator.of(context);
    await attempt(
      context,
      () => widget.study.change((core, now) => core.rename(name: name, now: now)),
    );
    // Um erro também fecha a folha: ela ficaria na frente do aviso.
    if (navigator.mounted && mounted) navigator.pop();
  }

  @override
  Widget build(BuildContext context) => SheetBody(
    title: 'Seu nome',
    hint: 'Aparece aqui e no computador.',
    children: [
      TextField(
        controller: _text,
        autofocus: true,
        maxLength: 40,
        textCapitalization: TextCapitalization.words,
        textInputAction: TextInputAction.done,
        decoration: const InputDecoration(labelText: 'Nome'),
        onSubmitted: (_) => _save(),
      ),
      const SizedBox(height: Space.s2),
      FilledButton(onPressed: _busy ? null : _save, child: const Text('Guardar')),
    ],
  );
}
