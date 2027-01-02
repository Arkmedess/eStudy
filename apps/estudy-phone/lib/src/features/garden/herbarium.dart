import 'dart:async';

import 'package:material_ui/material_ui.dart';

import '../../bridge/api/garden.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/rarity.dart';
import '../../shared/study.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';
import 'seed_art.dart';

/// Todas as plantas, por raridade; o que falta aparece em silhueta, com quanto falta.
class Herbarium extends StatelessWidget {
  const Herbarium({required this.study, required this.page, super.key});

  final Study study;
  final GardenPage page;

  static const _groups = [(0, 'Comuns'), (1, 'Raras'), (2, 'Lendárias')];

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final earned = page.seeds.where((seed) => seed.earned).length;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        const SizedBox(height: Space.s3),
        Semantics(header: true, child: Text('Herbário', style: text.titleLarge)),
        Text('$earned de ${page.seeds.length} plantas liberadas', style: text.bodySmall),
        const SizedBox(height: Space.s4),
        for (final (rarity, name) in _groups) ..._group(rarity, name),
      ],
    );
  }

  List<Widget> _group(int rarity, String name) {
    final seeds = [
      for (final earned in [true, false])
        ...page.seeds.where((seed) => seed.rarity == rarity && seed.earned == earned),
    ];
    if (seeds.isEmpty) return const [];
    return [
      RarityGroup(
        rarity: rarity,
        name: name,
        owned: seeds.where((seed) => seed.earned).length,
        least: 96,
        children: [for (final seed in seeds) _SeedTile(study: study, page: page, seed: seed)],
      ),
    ];
  }
}

class _SeedTile extends StatelessWidget {
  const _SeedTile({required this.study, required this.page, required this.seed});

  final Study study;
  final GardenPage page;
  final SeedItem seed;

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    final text = Theme.of(context).textTheme;
    final chosen = seed.key == page.seed;
    return Semantics(
      selected: chosen,
      child: TapCard(
        onTap: () => openSeed(context, study, page, seed),
        border: chosen ? c.accent : null,
        child: Padding(
          padding: const EdgeInsets.fromLTRB(Space.s2, Space.s3, Space.s2, Space.s2),
          child: Column(
            children: [
              SeedArt(study: study, seed: seed, size: 72),
              const SizedBox(height: Space.s2),
              Text(
                seed.name,
                style: text.labelSmall!.copyWith(color: seed.earned ? c.text : c.muted),
                textAlign: TextAlign.center,
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
              ),
              const Spacer(),
              if (chosen)
                Text('a próxima', style: text.labelSmall!.copyWith(color: c.accent))
              else if (!seed.earned)
                Text('${seed.done} de ${seed.needed}', style: text.labelSmall)
              else if (seed.grown > 0)
                Text('${seed.grown}×', style: text.labelSmall),
            ],
          ),
        ),
      ),
    );
  }
}

/// Abre uma planta de perto.
void openSeed(BuildContext context, Study study, GardenPage page, SeedItem seed) => unawaited(
  showSheet<void>(context, (context) => _SeedSheet(study: study, page: page, seed: seed)),
);

class _SeedSheet extends StatelessWidget {
  const _SeedSheet({required this.study, required this.page, required this.seed});

  final Study study;
  final GardenPage page;
  final SeedItem seed;

  static const _rarities = ['comum', 'rara', 'lendária'];

  Future<void> _choose(BuildContext context) async {
    final navigator = Navigator.of(context);
    await attempt(
      context,
      () => study.change((core, now) => core.chooseSeed(key: seed.key, now: now)),
    );
    // Um erro também fecha a folha: ela ficaria na frente do aviso.
    if (navigator.mounted && context.mounted) navigator.pop();
  }

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    final text = Theme.of(context).textTheme;
    final chosen = seed.key == page.seed;
    return SheetBody(
      title: seed.name,
      hint: '${seed.kind}, ${_rarities[seed.rarity.clamp(0, 2)]}',
      children: [
        Container(
          alignment: Alignment.center,
          padding: const EdgeInsets.symmetric(vertical: Space.s4),
          decoration: BoxDecoration(
            color: c.panel,
            borderRadius: BorderRadius.circular(c.cardRadius),
          ),
          child: SeedArt(study: study, seed: seed, size: 168),
        ),
        const SizedBox(height: Space.s3),
        if (seed.earned)
          Text(switch (seed.grown) {
            0 => 'Você ainda não cultivou nenhuma.',
            1 => 'Você já cultivou uma.',
            final grown => 'Você já cultivou $grown.',
          }, style: text.bodyMedium)
        else ...[
          Text('Para liberar: ${seed.rule}', style: text.bodyMedium),
          const SizedBox(height: Space.s2),
          Meter(seed.done / seed.needed, color: rarityTone(c, seed.rarity).solid),
          const SizedBox(height: Space.s1),
          Text('${seed.done} de ${seed.needed}', style: text.bodySmall),
        ],
        const SizedBox(height: Space.s4),
        if (seed.earned)
          FilledButton.icon(
            onPressed: chosen ? null : () => _choose(context),
            icon: const StudyIcon(Glyph.garden, size: 18),
            label: Text(chosen ? 'Cresce no próximo bloco' : 'Plantar no próximo bloco'),
          ),
      ],
    );
  }
}
