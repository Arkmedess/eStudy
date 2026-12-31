import 'dart:async';

import 'package:material_ui/material_ui.dart';

import '../../bridge/api/garden.dart';
import '../../shared/art.dart';
import '../../shared/dates.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/study.dart';
import '../../theme/tokens.dart';
import 'seed_art.dart';
import 'seeds_sheet.dart';

/// As plantas da semana, a próxima semente e o que está quase liberado.
class GardenScreen extends StatelessWidget {
  const GardenScreen({required this.study, super.key});

  final Study study;

  @override
  Widget build(BuildContext context) {
    final width = MediaQuery.sizeOf(context).width - Space.s4 * 2;
    final size = Size(width, width * 0.74);
    final dark = Theme.of(context).brightness == Brightness.dark;
    return Loaded(
      study: study,
      load: () =>
          study.core.garden(width: size.width, height: size.height, dark: dark, now: study.now),
      builder: (context, page) => StudyPage(
        title: 'Jardim',
        subtitle: _summary(page),
        children: [
          ClipRRect(
            borderRadius: BorderRadius.circular(StudyColors.of(context).cardRadius),
            child: Semantics(
              label: 'Jardim com ${page.weekPlants} plantas desta semana',
              child: Art(page.scene, size: size),
            ),
          ),
          const SizedBox(height: Space.s3),
          Panel(children: [_nextSeed(context, page)]),
          if (page.almost case final seed?)
            Panel(
              title: 'Quase lá',
              children: [
                ItemRow(
                  title: seed.name,
                  detail: seed.rule,
                  leading: SeedArt(study: study, seed: seed, size: 48),
                  footer: Meter(seed.done / seed.needed),
                  trailing: Text(
                    '${seed.done} de ${seed.needed}',
                    style: Theme.of(context).textTheme.bodySmall,
                  ),
                ),
              ],
            ),
          Panel(
            title: 'Esta semana',
            trailing: duration(page.week.fold(0, (sum, day) => sum + day)),
            children: [WeekBars(minutes: page.week, today: page.todayIndex)],
          ),
        ],
      ),
    );
  }

  static String _summary(GardenPage page) => [
    page.plants == 1 ? '1 planta' : '${page.plants} plantas',
    '${duration(page.minutes)} em foco',
    if (page.streak > 1) '${page.streak} dias seguidos',
  ].join(' · ');

  Widget _nextSeed(BuildContext context, GardenPage page) {
    final seed = page.seeds.firstWhere((seed) => seed.key == page.seed);
    return ItemRow(
      title: 'Próxima: ${seed.name}',
      detail: 'cresce no próximo bloco de foco',
      leading: SeedArt(study: study, seed: seed, size: 48),
      trailing: FilledButton.tonal(
        onPressed: () =>
            unawaited(showSheet<void>(context, (context) => SeedsSheet(study: study, page: page))),
        child: const Text('Trocar'),
      ),
    );
  }
}
