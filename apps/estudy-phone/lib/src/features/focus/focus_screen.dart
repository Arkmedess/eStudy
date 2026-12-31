import 'package:material_ui/material_ui.dart';

import '../../bridge/api.dart';
import '../../bridge/api/garden.dart';
import '../../shared/clock_face.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/pet_view.dart';
import '../../shared/study.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';
import 'focus_controller.dart';
import 'focus_dial.dart';
import 'focus_done.dart';
import 'focus_plant.dart';
import 'sound_sheet.dart';
import 'target_sheet.dart';

/// Relógio de foco, com a planta que cresce, o pet do lado e a pausa entre blocos.
class FocusScreen extends StatelessWidget {
  const FocusScreen({required this.study, required this.controller, super.key});

  final Study study;
  final FocusController controller;

  FocusController get _focus => controller;

  Future<void> _chooseTarget(BuildContext context) async {
    final choice = await showSheet<TargetChoice>(context, (context) => TargetSheet(study: study));
    if (choice != null) _focus.aim(choice.target);
  }

  Future<void> _chooseSound(BuildContext context) async {
    await showSheet<void>(context, (context) => SoundSheet(controller: _focus));
    _focus.settleSound();
  }

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: Listenable.merge([_focus, study.look]),
    builder: (context, _) {
      if (!_focus.ready) return const LoadingMessage();
      if (_focus.error case final error?) {
        return ProblemMessage(error: error, onRetry: _focus.sync);
      }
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
                if (_focus.lastResult case final result?)
                  FocusDone(study: study, controller: _focus, result: result)
                else ...[
                  if (_focus.block == null && !_focus.resting)
                    Segments<FocusPlan>(
                      options: {for (final p in FocusPlan.values) p: '${p.minutes} / ${p.rest}'},
                      selected: _focus.plan,
                      onSelected: (plan) => _focus.choose(plan: plan),
                    ),
                  _dialAndPet(box),
                  const SizedBox(height: Space.s4),
                  ..._below(context),
                ],
                if (_focus.silenced && (_focus.block != null || _focus.resting))
                  _hint(context, 'Os avisos do eStudy estão desligados: o fim não vai tocar.'),
              ],
            ),
          ),
        ),
      );
    },
  );

  Widget _dialAndPet(BoxConstraints box) {
    final side = (box.maxHeight * 0.48).clamp(210.0, box.maxWidth - Space.s6 * 2);
    final block = _focus.block;
    final pet = side * 0.34;
    return Stack(
      clipBehavior: Clip.none,
      alignment: Alignment.center,
      children: [
        SizedBox.square(
          dimension: side,
          child: RepaintBoundary(child: _dial(side)),
        ),
        Positioned(
          right: -Space.s6,
          bottom: -Space.s2,
          child: PetView(
            study: study,
            size: pet,
            mood: block != null && !block.paused ? PetMood.read : PetMood.sit,
          ),
        ),
      ],
    );
  }

  Widget _dial(double side) {
    final block = _focus.block;
    final idle = block == null && !_focus.resting;
    final planned = block?.plannedMinutes ?? (idle ? _focus.plan.minutes : _focus.plan.rest);
    return ValueListenableBuilder(
      valueListenable: _focus.remaining,
      builder: (context, left, _) => FocusDial(
        face: ClockFace.fromKey(study.look.value.clock) ?? ClockFace.marks,
        theme: study.look.value.theme,
        totalSeconds: planned * 60,
        leftSeconds: idle ? planned * 60 : left,
        paused: block?.paused ?? false,
        note: switch ((block?.paused, _focus.resting)) {
          (true, _) => 'em pausa',
          (_, true) => 'pausa',
          _ => null,
        },
        plant: FocusPlant(
          study: study,
          size: side * 0.3,
          ghost: idle,
          minutes: block == null ? _focus.plan.minutes : planned - (left / 60).ceil(),
        ),
      ),
    );
  }

  List<Widget> _below(BuildContext context) {
    if (_focus.block case final block?) return _active(context, block);
    if (_focus.resting) {
      return [
        Text('Levante, beba água', style: Theme.of(context).textTheme.titleLarge),
        const SizedBox(height: Space.s4),
        _mainButton('Voltar ao foco', Glyph.play, _focus.start),
        TextButton(onPressed: _focus.endRest, child: const Text('Encerrar a pausa')),
      ];
    }
    return _idle(context);
  }

  Widget _hint(BuildContext context, String text) => Padding(
    padding: const EdgeInsets.only(top: Space.s3),
    child: Semantics(
      liveRegion: true,
      child: Text(text, style: Theme.of(context).textTheme.bodySmall, textAlign: TextAlign.center),
    ),
  );

  List<Widget> _idle(BuildContext context) => [
    if (_focus.tooShort) _hint(context, 'Menos de 1 minuto: nada foi registrado.'),
    TextButton(
      onPressed: () => _chooseTarget(context),
      child: Text(
        _focus.target?.title ?? 'Escolher tarefa ou matéria',
        maxLines: 2,
        overflow: TextOverflow.ellipsis,
        textAlign: TextAlign.center,
      ),
    ),
    _soundButton(context),
    const SizedBox(height: Space.s2),
    _mainButton('Começar', Glyph.play, _focus.start),
  ];

  Widget _soundButton(BuildContext context) => TextButton.icon(
    onPressed: _focus.sound == null ? null : () => _chooseSound(context),
    icon: const StudyIcon(Glyph.sound, size: 18),
    label: Text(_focus.soundName),
  );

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
    ] else ...[
      _mainButton('Pausar', Glyph.pause, _focus.pause),
      const SizedBox(height: Space.s1),
      _soundButton(context),
    ],
  ];

  Widget _mainButton(String label, Glyph glyph, VoidCallback onPressed) => FilledButton.icon(
    onPressed: _focus.busy ? null : onPressed,
    icon: StudyIcon(glyph, size: 18),
    label: Text(label),
  );
}
