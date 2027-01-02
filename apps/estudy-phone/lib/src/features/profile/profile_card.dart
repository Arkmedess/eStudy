import 'package:material_ui/material_ui.dart';

import '../../bridge/api/profile.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/pet_view.dart';
import '../../shared/study.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';

/// A pessoa no alto de Mais; tocar leva ao Perfil.
class ProfileCard extends StatelessWidget {
  const ProfileCard({required this.study, required this.onTap, super.key});

  final Study study;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) => ConstrainedBox(
    // O lugar já fica guardado enquanto os dados chegam.
    constraints: const BoxConstraints(minHeight: 96),
    child: Loaded(
      study: study,
      load: () => study.core.profile(now: study.now),
      builder: (context, me) => TapCard(
        onTap: onTap,
        child: ProfileSummary(
          study: study,
          me: me,
          pet: 76,
          trailing: StudyIcon(Glyph.next, size: 18, color: StudyColors.of(context).muted),
        ),
      ),
    ),
  );
}

/// O pet, o nome, a sequência e as moedas.
class ProfileSummary extends StatelessWidget {
  const ProfileSummary({
    required this.study,
    required this.me,
    required this.pet,
    this.trailing,
    super.key,
  });

  final Study study;
  final ProfileView me;

  /// Lado do pet.
  final double pet;

  /// Com ele, a linha inteira é um botão, e o pet é só figura.
  final Widget? trailing;

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    final text = Theme.of(context).textTheme;
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: Space.s4, vertical: Space.s2),
      child: Row(
        children: [
          if (me.pet.isEmpty)
            _Initial(me.name, size: pet * 0.7)
          else
            IgnorePointer(
              ignoring: trailing != null,
              child: ExcludeSemantics(
                excluding: trailing != null,
                child: PetView(study: study, size: pet),
              ),
            ),
          const SizedBox(width: Space.s3),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(me.name, style: text.titleLarge, maxLines: 2, overflow: TextOverflow.ellipsis),
                if (me.pet.isNotEmpty) Text('com ${me.pet}', style: text.bodySmall),
                const SizedBox(height: Space.s2),
                Wrap(
                  spacing: Space.s3,
                  runSpacing: Space.s1,
                  crossAxisAlignment: WrapCrossAlignment.center,
                  children: [
                    _Count(
                      Glyph.flame,
                      me.streak == 0 ? c.muted : c.category(1).solid,
                      _streak(me.streak),
                    ),
                    if (me.coins case final coins?)
                      _Count(Glyph.coin, c.category(3).solid, '$coins', said: '$coins moedas'),
                  ],
                ),
              ],
            ),
          ),
          ?trailing,
        ],
      ),
    );
  }

  static String _streak(int days) => switch (days) {
    0 => 'sem sequência',
    1 => '1 dia seguido',
    _ => '$days dias seguidos',
  };
}

/// Ícone e número, na linha sob o nome.
class _Count extends StatelessWidget {
  const _Count(this.glyph, this.color, this.text, {this.said});

  final Glyph glyph;
  final Color color;
  final String text;

  /// Como o leitor de tela diz, quando o número sozinho não basta.
  final String? said;

  @override
  Widget build(BuildContext context) => Row(
    mainAxisSize: MainAxisSize.min,
    spacing: Space.s1,
    children: [
      StudyIcon(glyph, size: 16, color: color),
      Flexible(
        child: Text(text, semanticsLabel: said, style: Theme.of(context).textTheme.bodySmall),
      ),
    ],
  );
}

/// A primeira letra do nome, para quem escondeu o pet.
class _Initial extends StatelessWidget {
  const _Initial(this.name, {required this.size});

  final String name;
  final double size;

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    return ExcludeSemantics(
      child: Container(
        width: size,
        height: size,
        alignment: Alignment.center,
        decoration: BoxDecoration(shape: BoxShape.circle, color: c.category(0).chip),
        child: Text(
          name.characters.first.toUpperCase(),
          textScaler: TextScaler.noScaling,
          style: Theme.of(context).textTheme.headlineMedium!.copyWith(color: c.category(0).solid),
        ),
      ),
    );
  }
}
