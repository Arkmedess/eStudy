import 'package:material_ui/material_ui.dart';

import '../../bridge/api/studies.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/study.dart';
import '../../theme/tokens.dart';

/// Cria um cartão ou, sem resposta, um assunto para rever.
class NewCardSheet extends StatefulWidget {
  const NewCardSheet({required this.study, required this.subjects, super.key});

  final Study study;
  final List<SubjectItem> subjects;

  @override
  State<NewCardSheet> createState() => _NewCardSheetState();
}

class _NewCardSheetState extends State<NewCardSheet> {
  final _front = TextEditingController();
  final _back = TextEditingController();
  late String _subject = widget.subjects.first.name;

  @override
  void dispose() {
    _front.dispose();
    _back.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    final front = _front.text.trim();
    final back = _back.text.trim();
    final study = widget.study;
    final saved = await attempt(
      context,
      () => study.change(
        (core, now) => back.isEmpty
            ? core.addReview(subject: _subject, topic: front, inDays: 1, now: now)
            : core.addCard(subject: _subject, front: front, back: back, now: now),
      ),
    );
    if (saved && mounted) Navigator.pop(context);
  }

  @override
  Widget build(BuildContext context) => SheetBody(
    title: 'Novo cartão',
    hint: 'Sem resposta, vira um assunto para rever amanhã.',
    children: [
      Choices<String>(
        options: {for (final subject in widget.subjects) subject.name: subject.name},
        selected: _subject,
        onSelected: (name) => setState(() => _subject = name),
      ),
      const SizedBox(height: Space.s2),
      TextField(
        controller: _front,
        autofocus: true,
        textCapitalization: TextCapitalization.sentences,
        textInputAction: TextInputAction.next,
        maxLines: null,
        decoration: const InputDecoration(labelText: 'Pergunta ou assunto'),
      ),
      const SizedBox(height: Space.s2),
      TextField(
        controller: _back,
        textCapitalization: TextCapitalization.sentences,
        minLines: 2,
        maxLines: 6,
        decoration: const InputDecoration(labelText: 'Resposta'),
      ),
      const SizedBox(height: Space.s3),
      FilledButton(onPressed: _save, child: const Text('Guardar')),
    ],
  );
}
