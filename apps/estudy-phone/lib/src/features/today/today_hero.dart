import 'package:material_ui/material_ui.dart';

import '../../bridge/api/garden.dart';
import '../../shared/art.dart';
import '../../shared/coins.dart';
import '../../shared/dates.dart';
import '../../shared/pet_view.dart';
import '../../shared/study.dart';
import '../../theme/tokens.dart';

/// A paisagem do tema, com a saudação, as moedas e o pet.
class TodayHero extends StatelessWidget {
  const TodayHero({
    required this.study,
    required this.scene,
    required this.size,
    required this.subtitle,
    this.coins,
    super.key,
  });

  final Study study;

  /// Desenho do fundo; nulo para quem escolheu o fundo liso.
  final String? scene;
  final Size size;
  final String subtitle;
  final int? coins;

  @override
  Widget build(BuildContext context) {
    final c = StudyColors.of(context);
    final text = Theme.of(context).textTheme;
    final hour = study.clock().hour;
    final night = hour >= 22 || hour < 6;
    return Padding(
      padding: const EdgeInsets.only(bottom: Space.s3),
      child: ClipRRect(
        borderRadius: BorderRadius.circular(c.cardRadius),
        child: Stack(
          children: [
            Positioned.fill(child: ColoredBox(color: c.panel)),
            if (scene case final scene?)
              Art(scene, size: size, fit: BoxFit.cover)
            else
              SizedBox.fromSize(size: size),
            // Cada tema tem um céu; o véu garante a leitura em todos.
            Positioned.fill(
              child: DecoratedBox(
                decoration: BoxDecoration(
                  gradient: LinearGradient(
                    begin: Alignment.topLeft,
                    end: Alignment.bottomRight,
                    colors: [c.bg.withValues(alpha: 0.9), c.bg.withValues(alpha: 0)],
                    stops: const [0.15, 0.65],
                  ),
                ),
              ),
            ),
            Positioned(
              right: Space.s3,
              bottom: 0,
              child: PetView(
                study: study,
                size: size.height * 0.62,
                mood: night ? PetMood.sleep : PetMood.sit,
              ),
            ),
            Padding(
              padding: const EdgeInsets.all(Space.s4),
              child: Row(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Semantics(
                          header: true,
                          child: Text(_greeting(hour), style: text.headlineMedium),
                        ),
                        const SizedBox(height: Space.s1),
                        Text(dayAndMonth(study.clock()), style: text.titleSmall),
                        Text(subtitle, style: text.bodySmall!.copyWith(color: c.text)),
                      ],
                    ),
                  ),
                  if (coins case final coins?) Coins(coins),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}

String _greeting(int hour) => switch (hour) {
  < 5 || >= 18 => 'Boa noite',
  < 12 => 'Bom dia',
  _ => 'Boa tarde',
};
