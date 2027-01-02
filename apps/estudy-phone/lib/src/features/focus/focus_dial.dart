import 'dart:math' as math;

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

  /// A planta que cresce com o bloco, no tamanho que sobra acima do tempo.
  final Widget Function(double size)? plant;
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
            child: LayoutBuilder(
              builder: (context, box) {
                final radius = box.biggest.shortestSide / 2 * face.core;
                if (!face.hasNightCore) return _core(context, radius);
                return Theme(
                  data: studyTheme(Brightness.dark, theme),
                  child: Builder(builder: (context) => _core(context, radius)),
                );
              },
            ),
          ),
        ],
      ),
    );
  }

  /// O tempo fica sempre no centro e do mesmo tamanho; a planta e o recado se ajeitam em volta.
  Widget _core(BuildContext context, double radius) {
    final text = Theme.of(context).textTheme;
    final minutes = '${leftSeconds ~/ 60}'.padLeft(2, '0');
    final seconds = '${leftSeconds % 60}'.padLeft(2, '0');
    // Cinco algarismos de largura fixa ocupam três vezes a altura da letra.
    final size = math.min(FontSizes.heroTimer, radius * 0.56);
    final plantSize = radius * 0.56;
    return Stack(
      alignment: Alignment.center,
      children: [
        if (plant case final plant?)
          Transform.translate(
            offset: Offset(0, -size * 0.44 - Space.s1 - plantSize / 2),
            child: plant(plantSize),
          ),
        // Os algarismos ficam no alto da caixa da letra; isto os põe no centro de verdade.
        Transform.translate(
          offset: Offset(0, size * 0.09),
          child: Text(
            '$minutes:$seconds',
            textScaler: TextScaler.noScaling,
            style: text.displayLarge!.copyWith(fontSize: size, height: 1),
          ),
        ),
        if (note case final note?)
          Transform.translate(
            offset: Offset(0, size * 0.44 + radius * 0.2),
            child: SizedBox(
              width: radius * 1.3,
              height: radius * 0.24,
              child: FittedBox(
                fit: BoxFit.scaleDown,
                child: Text(note, style: text.bodyMedium),
              ),
            ),
          ),
      ],
    );
  }
}
