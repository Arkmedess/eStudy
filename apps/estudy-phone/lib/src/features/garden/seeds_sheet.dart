import 'package:material_ui/material_ui.dart';

import '../../bridge/api/garden.dart';
import '../../shared/loaded.dart';
import '../../shared/study.dart';
import '../../theme/tokens.dart';
import 'seed_art.dart';

/// Todas as sementes, com as liberadas na frente.
class SeedsSheet extends StatelessWidget {
  const SeedsSheet({required this.study, required this.page, super.key});

  final Study study;
  final GardenPage page;

  Future<void> _choose(BuildContext context, SeedItem seed) async {
    final chosen = await attempt(
      context,
      () => study.change((core, now) => core.chooseSeed(key: seed.key, now: now)),
    );
    if (chosen && context.mounted) Navigator.pop(context);
  }

  @override
  Widget build(BuildContext context) {
    final seeds = [
      ...page.seeds.where((seed) => seed.earned),
      ...page.seeds.where((seed) => !seed.earned),
    ];
    final scale = MediaQuery.textScalerOf(context).scale(1);
    return GridView.builder(
      padding: const EdgeInsets.all(Space.s4),
      gridDelegate: SliverGridDelegateWithMaxCrossAxisExtent(
        maxCrossAxisExtent: 130 * scale.clamp(1, 1.5),
        mainAxisExtent: 76 + 62 * scale,
        crossAxisSpacing: Space.s2,
        mainAxisSpacing: Space.s2,
      ),
      itemCount: seeds.length,
      itemBuilder: (context, index) => _tile(context, seeds[index]),
    );
  }

  Widget _tile(BuildContext context, SeedItem seed) {
    final c = StudyColors.of(context);
    final text = Theme.of(context).textTheme;
    final chosen = seed.key == page.seed;
    return Semantics(
      button: seed.earned,
      selected: chosen,
      child: Material(
        color: chosen ? c.accentSubtle : c.bg,
        borderRadius: BorderRadius.circular(c.controlRadius),
        clipBehavior: Clip.antiAlias,
        child: InkWell(
          onTap: seed.earned ? () => _choose(context, seed) : null,
          child: Padding(
            padding: const EdgeInsets.all(Space.s2),
            child: Column(
              children: [
                SeedArt(study: study, seed: seed, size: 60),
                const SizedBox(height: Space.s1),
                Text(
                  seed.name,
                  style: text.labelSmall!.copyWith(color: c.text),
                  textAlign: TextAlign.center,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
                if (!seed.earned)
                  Text(
                    seed.rule,
                    style: text.labelSmall,
                    textAlign: TextAlign.center,
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                  ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
