import 'package:material_ui/material_ui.dart';

import '../../bridge/api.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/study.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';
import 'focus_controller.dart';
import 'focus_dial.dart';

/// Relógio de foco de 25 ou 50 minutos.
class FocusScreen extends StatefulWidget {
  const FocusScreen({required this.study, required this.controller, super.key});

  final Study study;
  final FocusController controller;

  @override
  State<FocusScreen> createState() => _FocusScreenState();
}

class _FocusScreenState extends State<FocusScreen> {
  int _minutes = 25;
  TaskItem? _task;

  FocusController get _focus => widget.controller;

  Future<void> _chooseTask() async {
    final choice = await showModalBottomSheet<_TaskChoice>(
      context: context,
      isScrollControlled: true,
      builder: (context) => _TaskSheet(study: widget.study),
    );
    if (choice != null && mounted) setState(() => _task = choice.task);
  }

  Future<void> _start() async {
    await _focus.start(_minutes, _task?.id);
    if (mounted && _focus.error == null) setState(() => _task = null);
  }

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: _focus,
    builder: (context, _) {
      if (!_focus.ready) return const LoadingMessage();
      if (_focus.error case final error?) {
        return ProblemMessage(error: error, onRetry: _focus.sync);
      }
      final block = _focus.block;
      return LayoutBuilder(
        builder: (context, box) => SingleChildScrollView(
          padding: const EdgeInsets.all(Space.s4),
          child: ConstrainedBox(
            constraints: BoxConstraints(
              minHeight: box.maxHeight - Space.s4 * 2,
              minWidth: double.infinity,
            ),
            child: Column(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                _dial(block, box),
                const SizedBox(height: Space.s5),
                ...block == null ? _idle(context) : _active(context, block),
              ],
            ),
          ),
        ),
      );
    },
  );

  Widget _dial(FocusView? block, BoxConstraints box) {
    final side = (box.maxHeight * 0.46).clamp(200.0, box.maxWidth - Space.s8 * 2);
    return SizedBox.square(
      dimension: side,
      child: RepaintBoundary(
        child: ValueListenableBuilder(
          valueListenable: _focus.remaining,
          builder: (context, left, _) => FocusDial(
            totalSeconds: (block?.plannedMinutes ?? _minutes) * 60,
            leftSeconds: block == null ? _minutes * 60 : left,
            paused: block?.paused ?? false,
          ),
        ),
      ),
    );
  }

  List<Widget> _idle(BuildContext context) => [
    if (_focus.lastResult case final result?) ...[
      Semantics(
        liveRegion: true,
        child: Text(_summary(result), style: Theme.of(context).textTheme.titleSmall),
      ),
      const SizedBox(height: Space.s2),
    ],
    Choices<int>(
      options: const {25: '25 min', 50: '50 min'},
      selected: _minutes,
      onSelected: (minutes) => setState(() => _minutes = minutes),
    ),
    TextButton(
      onPressed: _chooseTask,
      child: Text(
        _task?.title ?? 'Escolher tarefa',
        maxLines: 2,
        overflow: TextOverflow.ellipsis,
        textAlign: TextAlign.center,
      ),
    ),
    const SizedBox(height: Space.s2),
    _mainButton('Começar', Glyph.play, _start),
  ];

  List<Widget> _active(BuildContext context, FocusView block) => [
    Text(
      block.title ?? 'Bloco livre',
      style: Theme.of(context).textTheme.titleLarge,
      maxLines: 2,
      overflow: TextOverflow.ellipsis,
      textAlign: TextAlign.center,
    ),
    const SizedBox(height: Space.s4),
    if (block.paused) ...[
      _mainButton('Continuar', Glyph.play, _focus.resume),
      const SizedBox(height: Space.s1),
      TextButton(
        onPressed: _focus.busy ? null : _focus.finish,
        child: const Text('Encerrar e guardar os minutos'),
      ),
    ] else
      _mainButton('Pausar', Glyph.pause, _focus.pause),
  ];

  Widget _mainButton(String label, Glyph glyph, VoidCallback onPressed) => FilledButton.icon(
    onPressed: _focus.busy ? null : onPressed,
    icon: StudyIcon(glyph, size: 18),
    label: Text(label),
  );
}

String _summary(FocusResult result) {
  final coins = switch (result.coins) {
    0 => '',
    1 => ' · 1 moeda',
    final n => ' · $n moedas',
  };
  return '${result.minutes} min registrados$coins';
}

/// Resposta da folha: uma tarefa, ou nenhuma para bloco livre.
class _TaskChoice {
  const _TaskChoice(this.task);

  final TaskItem? task;
}

class _TaskSheet extends StatelessWidget {
  const _TaskSheet({required this.study});

  final Study study;

  @override
  Widget build(BuildContext context) => SafeArea(
    child: ConstrainedBox(
      constraints: BoxConstraints(maxHeight: MediaQuery.sizeOf(context).height * 0.6),
      child: Loaded(
        study: study,
        load: () => study.core.openTasks(now: study.now),
        builder: (context, tasks) => ListView.builder(
          shrinkWrap: true,
          padding: const EdgeInsets.symmetric(vertical: Space.s3),
          itemCount: tasks.length + 1,
          itemBuilder: (context, index) {
            final task = index == 0 ? null : tasks[index - 1];
            return InkWell(
              onTap: () => Navigator.pop(context, _TaskChoice(task)),
              child: Container(
                constraints: const BoxConstraints(minHeight: Space.touch),
                alignment: Alignment.centerLeft,
                padding: const EdgeInsets.symmetric(horizontal: Space.s5, vertical: Space.s2),
                child: Text(
                  task?.title ?? 'Bloco livre',
                  style: Theme.of(context).textTheme.bodyLarge,
                ),
              ),
            );
          },
        ),
      ),
    ),
  );
}
