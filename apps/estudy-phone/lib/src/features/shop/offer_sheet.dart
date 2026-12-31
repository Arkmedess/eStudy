import 'dart:async';

import 'package:material_ui/material_ui.dart';

import '../../bridge/api/garden.dart';
import '../../bridge/api/shop.dart';
import '../../shared/clock_face.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/pet_view.dart';
import '../../shared/study.dart';
import '../../theme/tokens.dart';
import 'offer_art.dart';

/// A oferta de perto, com o pet e o relógio vivos, e o que dá para fazer com ela.
class OfferSheet extends StatefulWidget {
  const OfferSheet({required this.study, required this.offer, required this.page, super.key});

  final Study study;
  final ShopOffer offer;
  final ShopPage page;

  @override
  State<OfferSheet> createState() => _OfferSheetState();
}

class _OfferSheetState extends State<OfferSheet> {
  bool _busy = false;

  ShopOffer get _offer => widget.offer;

  Future<void> _do(String said, Future<void> Function() action) async {
    setState(() => _busy = true);
    final messenger = ScaffoldMessenger.of(context);
    final navigator = Navigator.of(context);
    // Um erro também fecha a folha: ela ficaria na frente do aviso.
    final done = await attempt(context, action);
    if (navigator.mounted && mounted) navigator.pop();
    if (done) messenger.showSnackBar(SnackBar(content: Text(said)));
  }

  Future<void> _buy() => _do(
    '${_offer.name} já está em uso.',
    () => widget.study.change((core, now) => core.buy(key: _offer.key, now: now)),
  );

  Future<void> _equip(String said) =>
      _do(said, () => widget.study.change((core, now) => core.equip(key: _offer.key, now: now)));

  String? get _hint {
    final parts = [?_rarity(_offer.rarity), if (_offer.note.isNotEmpty) _offer.note];
    return parts.isEmpty ? null : parts.join(' ');
  }

  @override
  Widget build(BuildContext context) => SheetBody(
    title: _offer.name,
    hint: _hint,
    children: [
      _preview(context),
      const SizedBox(height: Space.s3),
      if (_offer.elsewhere.isNotEmpty) ...[
        Text(
          'Só aparece no computador: ${_offer.elsewhere.join(', ')}.',
          style: Theme.of(context).textTheme.bodySmall,
        ),
        const SizedBox(height: Space.s3),
      ],
      _action(),
    ],
  );

  Widget _preview(BuildContext context) {
    final c = StudyColors.of(context);
    return ClipRRect(
      borderRadius: BorderRadius.circular(c.cardRadius),
      child: LayoutBuilder(
        builder: (context, box) {
          final size = Size(box.maxWidth, 190);
          final look = _offer.preview;
          final face = ClockFace.fromKey(look.clock ?? '');
          final alone = look.backdrop == null && look.theme == null;
          return SizedBox.fromSize(
            size: size,
            child: switch (face) {
              final face? when alone => ColoredBox(
                color: c.panel,
                child: Padding(
                  padding: const EdgeInsets.all(Space.s3),
                  child: ClockFaceView(
                    face: face,
                    progress: 0.4,
                    color: c.vivid,
                    theme: widget.study.look.value.theme,
                  ),
                ),
              ),
              _ when alone && look.pet.isNotEmpty => ColoredBox(
                color: c.panel,
                child: Center(
                  child: PetView(
                    study: widget.study,
                    size: 168,
                    wearing: look.pet,
                    mood: PetMood.sit,
                  ),
                ),
              ),
              _ => OfferArt(study: widget.study, offer: _offer, size: size, large: true),
            },
          );
        },
      ),
    );
  }

  Widget _action() {
    final missing = _offer.price - widget.page.balance;
    final (label, action) = switch (_offer.offering) {
      Offering.worn when _offer.aisle == Aisle.accessories => (
        'Tirar',
        () => _equip('${_offer.name} guardado.'),
      ),
      Offering.worn => ('Em uso', null),
      Offering.owned => ('Usar', () => _equip('${_offer.name} já está em uso.')),
      Offering.forSale when widget.page.locked => ('A carteira está travada', null),
      Offering.forSale when missing > 0 => ('Faltam $missing moedas', null),
      Offering.forSale => ('Comprar por ${_offer.price} moedas', _buy),
    };
    return FilledButton(
      onPressed: _busy || action == null ? null : () => unawaited(action()),
      child: Text(label),
    );
  }
}

String? _rarity(int rarity) => switch (rarity) {
  1 => 'Raro.',
  2 => 'Lendário.',
  _ => null,
};
