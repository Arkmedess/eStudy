import 'package:material_ui/material_ui.dart';

import '../theme/icons.dart';
import '../theme/tokens.dart';

/// Saldo de moedas.
class Coins extends StatelessWidget {
  const Coins(this.amount, {super.key});

  final int amount;

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    return Semantics(
      container: true,
      label: '$amount moedas',
      excludeSemantics: true,
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
        decoration: BoxDecoration(
          color: c.card,
          borderRadius: BorderRadius.circular(c.controlRadius),
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          spacing: 5,
          children: [
            StudyIcon(Glyph.coin, size: 16, color: c.category(3).solid),
            Text('$amount', style: Theme.of(context).textTheme.titleSmall),
          ],
        ),
      ),
    );
  }
}
