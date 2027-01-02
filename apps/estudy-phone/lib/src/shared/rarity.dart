import 'package:material_ui/material_ui.dart';

import '../theme/tokens.dart';
import 'panel.dart';

/// Cor de uma raridade do núcleo: 0 comum, 1 rara, 2 lendária.
CategoryTone rarityTone(StudyColors colors, int rarity) => colors.category(switch (rarity) {
  2 => 3,
  1 => 2,
  _ => 0,
});

/// Peças de uma raridade, com o nome dela e quantas a pessoa já tem.
class RarityGroup extends StatelessWidget {
  const RarityGroup({
    required this.rarity,
    required this.name,
    required this.owned,
    required this.least,
    required this.children,
    super.key,
  });

  final int rarity;
  final String name;
  final int owned;

  /// Menor largura de cada peça.
  final double least;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final tone = rarityTone(StudyColors.of(context), rarity);
    return Padding(
      padding: const EdgeInsets.only(bottom: Space.s5),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Semantics(
            header: true,
            child: Row(
              children: [
                // Uma, duas ou três gotas: a raridade não depende só da cor.
                for (var drop = 0; drop <= rarity; drop++)
                  Padding(
                    padding: const EdgeInsets.only(right: 3),
                    child: Transform.rotate(
                      angle: 0.785,
                      child: SizedBox.square(dimension: 7, child: ColoredBox(color: tone.solid)),
                    ),
                  ),
                const SizedBox(width: Space.s1),
                Expanded(child: Text(name, style: text.titleSmall)),
                Text('$owned de ${children.length}', style: text.bodySmall),
              ],
            ),
          ),
          const SizedBox(height: Space.s2),
          TileGrid(least: least, children: children),
        ],
      ),
    );
  }
}
