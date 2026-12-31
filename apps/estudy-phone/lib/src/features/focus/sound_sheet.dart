import 'package:material_ui/material_ui.dart';

import '../../bridge/api/sound.dart';
import '../../shared/panel.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';
import 'focus_controller.dart';

/// Escolha do som de fundo; tocar em um já o faz soar.
class SoundSheet extends StatelessWidget {
  const SoundSheet({required this.controller, super.key});

  final FocusController controller;

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: controller,
    builder: (context, _) {
      final view = controller.sound;
      final c = StudyColors.of(context);
      return SheetBody(
        title: 'Som do foco',
        hint: 'Toca enquanto o bloco corre, mesmo com a tela apagada.',
        children: [
          if (controller.hasSound) _Volume(controller: controller),
          for (final sound in view?.sounds ?? const <SoundItem>[])
            Semantics(
              selected: sound.key == view!.chosen,
              child: ItemRow(
                title: sound.name,
                trailing: sound.key == view.chosen
                    ? StudyIcon(Glyph.check, size: 18, color: c.accent)
                    : null,
                onTap: () => controller.chooseSound(key: sound.key),
              ),
            ),
        ],
      );
    },
  );
}

class _Volume extends StatefulWidget {
  const _Volume({required this.controller});

  final FocusController controller;

  @override
  State<_Volume> createState() => _VolumeState();
}

class _VolumeState extends State<_Volume> {
  late double _value = widget.controller.sound!.volume.toDouble();

  @override
  Widget build(BuildContext context) => Row(
    children: [
      const SizedBox(width: Space.s4),
      Text('Volume', style: Theme.of(context).textTheme.bodySmall),
      Expanded(
        child: Slider(
          max: 100,
          value: _value,
          label: 'Volume',
          semanticFormatterCallback: (value) => '${value.round()} por cento',
          onChanged: (value) => setState(() => _value = value),
          onChangeEnd: (value) => widget.controller.chooseSound(volume: value.round()),
        ),
      ),
    ],
  );
}
