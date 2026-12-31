import 'dart:async';

import 'package:material_ui/material_ui.dart';

import '../../shared/art.dart';
import '../../shared/study.dart';
import '../../theme/tokens.dart';

/// A planta da semente escolhida, do tamanho que `minutes` de foco dão.
class FocusPlant extends StatefulWidget {
  const FocusPlant({
    required this.study,
    required this.minutes,
    required this.size,
    this.ghost = false,
    super.key,
  });

  final Study study;
  final int minutes;
  final double size;

  /// Só a silhueta, antes de o bloco começar.
  final bool ghost;

  @override
  State<FocusPlant> createState() => _FocusPlantState();
}

class _FocusPlantState extends State<FocusPlant> {
  String? _svg;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    unawaited(_read());
  }

  @override
  void didUpdateWidget(FocusPlant old) {
    super.didUpdateWidget(old);
    if (old.minutes != widget.minutes || old.ghost != widget.ghost) unawaited(_read());
  }

  Future<void> _read() async {
    final minutes = widget.minutes;
    final c = StudyColors.of(context);
    try {
      final svg = await widget.study.core.plant(
        minutes: minutes,
        ghost: widget.ghost ? hexOf(Color.alphaBlend(c.border, c.card)) : null,
        dark: Theme.of(context).brightness == Brightness.dark,
        now: widget.study.now,
      );
      if (mounted && minutes == widget.minutes) setState(() => _svg = svg);
    } on Object {
      // Enfeite: sem a planta, o relógio continua.
      return;
    }
  }

  @override
  Widget build(BuildContext context) => switch (_svg) {
    null => SizedBox.square(dimension: widget.size),
    final svg => Art(svg, size: Size.square(widget.size)),
  };
}
