import 'package:material_ui/material_ui.dart';

import '../../bridge/api/garden.dart';
import '../../bridge/api/shop.dart';
import '../../shared/art.dart';
import '../../shared/clock_face.dart';
import '../../shared/study.dart';
import '../../theme/app_theme.dart';
import '../../theme/tokens.dart';

/// Miniatura do que a oferta muda, desenhada com as próprias peças.
class OfferArt extends StatelessWidget {
  const OfferArt({
    required this.study,
    required this.offer,
    required this.size,
    this.large = false,
    super.key,
  });

  final Study study;
  final ShopOffer offer;
  final Size size;

  /// De perto, o tema mostra a letra dele no lugar dos riscos.
  final bool large;

  @override
  Widget build(BuildContext context) {
    final look = offer.preview;
    final theme = look.theme;
    if (theme == null) return _pieces(context);
    return Theme(
      data: studyTheme(Theme.of(context).brightness, theme),
      child: Builder(builder: offer.aisle == Aisle.themes ? _page : _pieces),
    );
  }

  /// O app em miniatura: a paisagem, um cartão e um botão, com as cores e os cantos do tema.
  Widget _page(BuildContext context) {
    final c = StudyColors.of(context);
    Widget line(double width, Color color) => FractionallySizedBox(
      widthFactor: width,
      child: Container(
        height: 5,
        decoration: BoxDecoration(color: color, borderRadius: BorderRadius.circular(3)),
      ),
    );
    return ColoredBox(
      color: c.bg,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Expanded(flex: 5, child: _scene(Size(size.width, size.height * 0.46))),
          Expanded(
            flex: 6,
            child: Container(
              margin: const EdgeInsets.all(Space.s2),
              padding: const EdgeInsets.all(Space.s2),
              decoration: BoxDecoration(
                color: c.card,
                borderRadius: BorderRadius.circular(c.cardRadius / 2),
              ),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: large
                    ? [
                        Text(offer.name, style: Theme.of(context).textTheme.titleLarge),
                        Text(
                          'Os textos ficam assim.',
                          style: Theme.of(context).textTheme.bodySmall,
                        ),
                        line(0.35, c.accent),
                      ]
                    : [
                        line(0.7, c.text),
                        line(0.45, c.muted.withValues(alpha: 0.5)),
                        line(0.35, c.accent),
                      ],
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _pieces(BuildContext context) {
    final c = StudyColors.of(context);
    final look = offer.preview;
    final alone = look.backdrop == null;
    final pet = size.height * (alone ? 0.86 : 0.62);
    final clock = size.height * (alone ? 0.86 : 0.5);
    return ColoredBox(
      color: c.panel,
      child: Stack(
        children: [
          if (!alone) _scene(size),
          if (ClockFace.fromKey(look.clock ?? '') case final face?)
            Align(
              alignment: alone ? Alignment.center : const Alignment(-0.8, -0.4),
              child: SizedBox.square(
                dimension: clock,
                child: ClockFaceView(
                  face: face,
                  progress: 0.4,
                  color: c.vivid,
                  theme: look.theme ?? study.look.value.theme,
                  still: true,
                ),
              ),
            ),
          if (look.pet.isNotEmpty)
            Align(
              alignment: alone ? Alignment.bottomCenter : const Alignment(0.85, 1),
              child: ArtFrom(
                study: study,
                name: offer.key,
                size: Size.square(pet),
                load: (core) async =>
                    (await core.petWearing(items: look.pet, mood: PetMood.sit, seconds: 0)).svg,
              ),
            ),
        ],
      ),
    );
  }

  Widget _scene(Size size) => Builder(
    builder: (context) {
      final dark = Theme.of(context).brightness == Brightness.dark;
      return ArtFrom(
        study: study,
        name: '${offer.key} $dark',
        size: size,
        fit: BoxFit.cover,
        load: (core) => core.backdrop(
          item: offer.preview.backdrop!,
          width: size.width,
          height: size.height,
          dark: dark,
        ),
      );
    },
  );
}
