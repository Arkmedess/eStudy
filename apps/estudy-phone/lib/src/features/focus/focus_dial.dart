import 'package:material_ui/material_ui.dart';

import '../../shared/clock_face.dart';
import '../../theme/app_theme.dart';
import '../../theme/tokens.dart';

/// O mostrador escolhido na Loja, com a planta do bloco e o tempo no miolo.
class FocusDial extends StatelessWidget {
  const FocusDial({
    required this.face,
    required this.theme,
    required this.totalSeconds,
    required this.leftSeconds,
    required this.paused,
    this.plant,
    this.note,
    super.key,
  });

  final ClockFace face;

  /// Nome curto do tema em uso.
  final String theme;
  final int totalSeconds;
  final int leftSeconds;
  final bool paused;

  /// A planta que cresce com o bloco.
  final Widget? plant;
  final String? note;

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    return Semantics(
      label: 'Faltam ${leftSeconds ~/ 60} minutos${paused ? ', em pausa' : ''}',
      excludeSemantics: true,
      child: Stack(
        fit: StackFit.expand,
        children: [
          ClockFaceView(
            face: face,
            progress: 1 - leftSeconds / totalSeconds,
            color: paused ? c.warning : c.vivid,
            theme: theme,
          ),
          // O toque vai para o mostrador, que se mexe com ele.
          IgnorePointer(
            child: FractionallySizedBox(
              widthFactor: face.coreScale * 0.47,
              heightFactor: face.coreScale * 0.5,
              child: FittedBox(
                fit: BoxFit.scaleDown,
                child: face.hasNightCore
                    ? Theme(
                        data: studyTheme(Brightness.dark, theme),
                        child: Builder(builder: _core),
                      )
                    : _core(context),
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _core(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final minutes = '${leftSeconds ~/ 60}'.padLeft(2, '0');
    final seconds = '${leftSeconds % 60}'.padLeft(2, '0');
    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        ?plant,
        Text('$minutes:$seconds', style: text.displayLarge),
        if (note case final note?) Text(note, style: text.bodyMedium),
      ],
    );
  }
}
