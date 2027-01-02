import 'dart:async';
import 'dart:typed_data';

import 'package:material_ui/material_ui.dart';

import '../../bridge/api/medals.dart';
import '../../bridge/api/profile.dart';
import '../../shared/art.dart';
import '../../shared/dates.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/study.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';
import 'medal_view.dart';
import 'profile_card.dart';
import 'rename_sheet.dart';

/// A pessoa: nome, pet, números e as conquistas.
class ProfileScreen extends StatelessWidget {
  const ProfileScreen({required this.study, super.key});

  final Study study;

  @override
  Widget build(BuildContext context) => Loaded(
    study: study,
    load: () async =>
        (await study.core.profile(now: study.now), await study.core.medals(now: study.now)),
    builder: (context, data) {
      final (me, page) = data;
      return StudyPage(
        title: 'Perfil',
        action: IconButton(
          tooltip: 'Trocar o nome',
          onPressed: () => unawaited(
            showSheet<void>(context, (context) => RenameSheet(study: study, name: me.name)),
          ),
          icon: const StudyIcon(Glyph.pencil),
        ),
        children: [
          Panel(
            children: [ProfileSummary(study: study, me: me, pet: 92)],
          ),
          _numbers(context, me),
          const SizedBox(height: Space.s3),
          _streak(context, page),
          _medals(context, page),
          Panel(
            title: 'Itens que elas rendem',
            children: [for (final prize in page.prizes) _prize(context, prize)],
          ),
        ],
      );
    },
  );

  Widget _numbers(BuildContext context, ProfileView me) => TileGrid(
    least: 96,
    most: 3,
    children: [
      _Number(Glyph.timer, 2, duration(me.minutes), 'em foco'),
      _Number(Glyph.garden, 0, '${me.plants}', me.plants == 1 ? 'planta' : 'plantas'),
      _Number(Glyph.medal, 3, '${me.medals}', me.medals == 1 ? 'medalha' : 'medalhas'),
    ],
  );

  /// As ganhas na frente e, das outras, as que faltam menos.
  Widget _medals(BuildContext context, MedalsPage page) {
    final earned = page.medals.where((medal) => medal.daysAgo != null).toList()
      ..sort((a, b) => a.daysAgo!.compareTo(b.daysAgo!));
    final missing = page.medals.where((medal) => medal.daysAgo == null).toList()
      ..sort((a, b) => (b.done / b.needed).compareTo(a.done / a.needed));
    return Panel(
      title: 'Conquistas',
      trailing: '${earned.length} de ${page.medals.length} medalhas',
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(Space.s3, Space.s2, Space.s3, Space.s1),
          child: TileGrid(
            least: 88,
            children: [
              for (final medal in [...earned, ...missing]) _medal(context, medal),
            ],
          ),
        ),
      ],
    );
  }

  Widget _streak(BuildContext context, MedalsPage page) => Panel(
    title: switch (page.streak) {
      0 => 'Sem sequência agora',
      1 => '1 dia seguido',
      final days => '$days dias seguidos',
    },
    trailing: page.best > page.streak ? 'melhor: ${page.best}' : null,
    children: [
      _Weeks(page.days),
      PanelText(switch (page.shields) {
        0 => 'Últimas cinco semanas.',
        1 => 'Uma proteção guardada cobre um dia sem estudo.',
        final kept => '$kept proteções guardadas cobrem dias sem estudo.',
      }),
    ],
  );

  Widget _medal(BuildContext context, MedalItem medal) {
    final text = Theme.of(context).textTheme;
    return MergeSemantics(
      child: Semantics(
        button: true,
        child: InkWell(
          borderRadius: BorderRadius.circular(StudyColors.of(context).controlRadius),
          onTap: () =>
              unawaited(showSheet<void>(context, (context) => _MedalSheet(medal, study.clock()))),
          child: Padding(
            padding: const EdgeInsets.symmetric(vertical: Space.s2, horizontal: Space.s1),
            child: Column(
              children: [
                MedalView(medal, size: 68),
                const SizedBox(height: 6),
                Text(medal.name, style: text.labelSmall, textAlign: TextAlign.center, maxLines: 2),
              ],
            ),
          ),
        ),
      ),
    );
  }

  Widget _prize(BuildContext context, PrizeItem prize) => ItemRow(
    title: prize.name,
    detail: prize.owned
        ? (prize.onPet ? 'para o pet' : 'para o Jardim')
        : 'vem com a medalha ${prize.medal}',
    leading: ArtFrom(
      study: study,
      name: prize.key,
      size: const Size.square(48),
      load: (core) => core.prizeArt(key: prize.key),
    ),
    trailing: prize.owned
        ? FilledButton.tonal(
            onPressed: () => attempt(
              context,
              () => study.change((core, now) => core.togglePrize(key: prize.key, now: now)),
            ),
            child: Text(prize.used ? 'Guardar' : 'Usar'),
          )
        : null,
  );
}

/// Um número da pessoa desde o começo.
class _Number extends StatelessWidget {
  const _Number(this.glyph, this.color, this.value, this.label);

  final Glyph glyph;

  /// Posição na paleta de categorias.
  final int color;
  final String value;
  final String label;

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    final text = Theme.of(context).textTheme;
    return MergeSemantics(
      child: Container(
        padding: const EdgeInsets.all(Space.s3),
        decoration: BoxDecoration(color: c.card, borderRadius: BorderRadius.circular(c.cardRadius)),
        child: Column(
          children: [
            StudyIcon(glyph, size: 20, color: c.category(color).solid),
            const SizedBox(height: Space.s1),
            Text(value, style: text.titleMedium, textAlign: TextAlign.center),
            Text(label, style: text.bodySmall, textAlign: TextAlign.center),
          ],
        ),
      ),
    );
  }
}

/// Cinco semanas, uma por linha, com hoje no fim: cheio é dia ativo, contorno é dia protegido.
class _Weeks extends StatelessWidget {
  const _Weeks(this.days);

  final Uint8List days;

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    final active = days.where((day) => day == 1).length;
    return Semantics(
      label: '$active dias ativos nas últimas cinco semanas',
      child: Padding(
        padding: const EdgeInsets.fromLTRB(Space.s4, Space.s2, Space.s4, Space.s2),
        child: Column(
          spacing: 5,
          children: [
            for (var week = 0; week < days.length; week += 7)
              Row(
                spacing: 5,
                children: [
                  for (final day in days.sublist(week, week + 7))
                    Expanded(
                      child: Container(
                        height: 14,
                        decoration: BoxDecoration(
                          color: day == 1 ? c.vivid : c.panel,
                          border: day == 2 ? Border.all(color: c.vivid, width: 1.5) : null,
                          borderRadius: BorderRadius.circular(4),
                        ),
                      ),
                    ),
                ],
              ),
          ],
        ),
      ),
    );
  }
}

class _MedalSheet extends StatelessWidget {
  const _MedalSheet(this.medal, this.today);

  final MedalItem medal;
  final DateTime today;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final when = medal.daysAgo;
    return SheetBody(
      title: medal.name,
      hint: medal.ask,
      children: [
        Center(child: MedalView(medal, size: 132)),
        const SizedBox(height: Space.s3),
        Text(
          when == null ? '${medal.done} de ${medal.needed}' : 'Ganha ${relativeDay(-when, today)}',
          style: text.titleSmall,
          textAlign: TextAlign.center,
        ),
        if (medal.prize case final prize?)
          Text('Rende: $prize', style: text.bodySmall, textAlign: TextAlign.center),
      ],
    );
  }
}
