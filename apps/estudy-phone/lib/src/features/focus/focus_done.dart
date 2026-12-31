import 'package:material_ui/material_ui.dart';

import '../../bridge/api.dart';
import '../../bridge/api/garden.dart';
import '../../shared/panel.dart';
import '../../shared/pet_view.dart';
import '../../shared/study.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';
import 'focus_controller.dart';
import 'focus_plant.dart';

/// Fim do bloco: a planta que cresceu, o que ele rendeu e a pausa como próximo passo.
class FocusDone extends StatelessWidget {
  const FocusDone({required this.study, required this.controller, required this.result, super.key});

  final Study study;
  final FocusController controller;
  final FocusResult result;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    return Panel(
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(Space.s4, Space.s3, Space.s4, Space.s1),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Row(
                mainAxisAlignment: MainAxisAlignment.center,
                crossAxisAlignment: CrossAxisAlignment.end,
                spacing: Space.s3,
                children: [
                  FocusPlant(study: study, minutes: result.minutes, size: 148),
                  PetView(study: study, size: 96, mood: PetMood.cheer),
                ],
              ),
              const SizedBox(height: Space.s4),
              Semantics(
                liveRegion: true,
                child: Column(
                  children: [
                    Text('Bloco concluído', style: text.titleLarge),
                    const SizedBox(height: Space.s1),
                    Text(_summary(result), style: text.bodySmall, textAlign: TextAlign.center),
                  ],
                ),
              ),
              const SizedBox(height: Space.s4),
              FilledButton.icon(
                onPressed: controller.rest,
                icon: const StudyIcon(Glyph.pause, size: 18),
                label: Text('Pausa de ${controller.plan.rest} min'),
              ),
              const SizedBox(height: Space.s1),
              Row(
                children: [
                  Expanded(
                    child: TextButton(
                      onPressed: controller.busy ? null : controller.start,
                      child: const Text('Outro bloco'),
                    ),
                  ),
                  Expanded(
                    child: TextButton(onPressed: controller.choose, child: const Text('Fechar')),
                  ),
                ],
              ),
            ],
          ),
        ),
      ],
    );
  }
}

String _summary(FocusResult result) {
  final coins = switch (result.coins) {
    0 => '',
    1 => ' · 1 moeda',
    final n => ' · $n moedas',
  };
  return '${result.minutes} min registrados$coins';
}
