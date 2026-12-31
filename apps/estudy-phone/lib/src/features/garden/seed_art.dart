import 'dart:async';

import 'package:material_ui/material_ui.dart';

import '../../bridge/api/garden.dart';
import '../../shared/art.dart';
import '../../shared/study.dart';
import '../../theme/tokens.dart';

/// A planta crescida de uma semente; só a silhueta enquanto não foi liberada.
class SeedArt extends StatefulWidget {
  const SeedArt({required this.study, required this.seed, required this.size, super.key});

  final Study study;
  final SeedItem seed;
  final double size;

  @override
  State<SeedArt> createState() => _SeedArtState();
}

class _SeedArtState extends State<SeedArt> {
  /// Minutos que deixam qualquer planta no tamanho final.
  static const _grown = 50;

  String? _svg;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    unawaited(_read());
  }

  @override
  void didUpdateWidget(SeedArt old) {
    super.didUpdateWidget(old);
    if (old.seed.key != widget.seed.key) unawaited(_read());
  }

  Future<void> _read() async {
    final seed = widget.seed;
    final c = StudyColors.of(context);
    try {
      final svg = await widget.study.core.plant(
        key: seed.key,
        minutes: _grown,
        ghost: seed.earned ? null : hexOf(Color.alphaBlend(c.border, c.card)),
        dark: Theme.of(context).brightness == Brightness.dark,
        now: widget.study.now,
      );
      if (mounted && seed.key == widget.seed.key) setState(() => _svg = svg);
    } on Object {
      // Enfeite: o nome da semente ao lado já basta.
      return;
    }
  }

  @override
  Widget build(BuildContext context) => switch (_svg) {
    null => SizedBox.square(dimension: widget.size),
    final svg => Art(svg, size: Size.square(widget.size)),
  };
}
