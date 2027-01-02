import 'dart:async';

import 'package:material_ui/material_ui.dart';

import '../../bridge/api/shop.dart';
import '../../shared/coins.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/rarity.dart';
import '../../shared/study.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';
import 'offer_art.dart';
import 'offer_sheet.dart';

/// Loja: o check-in do dia e, para cada parte da aparência, o que há por raridade.
class ShopScreen extends StatefulWidget {
  const ShopScreen({required this.study, super.key});

  final Study study;

  @override
  State<ShopScreen> createState() => _ShopScreenState();
}

class _ShopScreenState extends State<ShopScreen> {
  static const _aisles = {
    Aisle.sets: 'Conjuntos',
    Aisle.pets: 'Pets',
    Aisle.accessories: 'Acessórios',
    Aisle.themes: 'Temas',
    Aisle.clocks: 'Relógios',
    Aisle.backdrops: 'Fundos',
  };

  static const _rarities = [(2, 'Lendários'), (1, 'Raros'), (0, 'Comuns')];

  Aisle _aisle = Aisle.sets;

  Study get study => widget.study;

  @override
  Widget build(BuildContext context) => Loaded(
    study: study,
    load: () => study.core.shop(now: study.now),
    builder: (context, page) => StudyPage(
      title: 'Loja',
      action: Coins(page.balance),
      children: [
        _checkIn(context, page),
        Choices(
          options: _aisles,
          selected: _aisle,
          onSelected: (aisle) => setState(() => _aisle = aisle),
        ),
        const SizedBox(height: Space.s3),
        for (final (rarity, name) in _rarities) ..._group(page, rarity, name),
      ],
    ),
  );

  List<Widget> _group(ShopPage page, int rarity, String name) {
    final offers = [
      ...page.offers.where((offer) => offer.aisle == _aisle && offer.rarity == rarity),
    ];
    if (offers.isEmpty) return const [];
    final wide = _aisle == Aisle.sets;
    return [
      RarityGroup(
        rarity: rarity,
        name: name,
        owned: offers.where((offer) => offer.offering != Offering.forSale).length,
        least: wide ? 240 : 140,
        children: [
          for (final offer in offers)
            _OfferCard(key: ValueKey(offer.key), study: study, page: page, offer: offer),
        ],
      ),
    ];
  }

  Widget _checkIn(BuildContext context, ShopPage page) {
    if (page.locked) {
      return const Panel(
        children: [PanelText('A carteira está travada: há lançamentos que não conferem.')],
      );
    }
    final c = StudyColors.of(context);
    return Panel(
      children: [
        ItemRow(
          title: page.canCheckIn ? 'Check-in de hoje' : 'Check-in feito',
          detail: _next(page),
          leading: IconBadge(Glyph.coin, tone: c.category(3)),
          trailing: page.canCheckIn
              ? FilledButton.tonal(onPressed: () => _claim(context), child: const Text('Fazer'))
              : StudyIcon(Glyph.check, size: 20, color: c.success),
        ),
      ],
    );
  }

  static String _next(ShopPage page) => switch (page.nextBonus) {
    null => 'todos os bônus do mês já vieram',
    Bonus(missing: 1, :final coins) => 'falta 1 para +$coins',
    Bonus(:final missing, :final coins) => 'faltam $missing para +$coins',
  };

  Future<void> _claim(BuildContext context) async {
    var earned = 0;
    final done = await attempt(
      context,
      () => study.change((core, now) async => earned = await core.checkIn(now: now)),
    );
    if (done && context.mounted) tell(context, 'Entraram $earned moedas.');
  }
}

class _OfferCard extends StatelessWidget {
  const _OfferCard({required this.study, required this.page, required this.offer, super.key});

  final Study study;
  final ShopPage page;
  final ShopOffer offer;

  static const _art = 116.0;

  @override
  Widget build(BuildContext context) => TapCard(
    onTap: () => unawaited(
      showSheet<void>(context, (context) => OfferSheet(study: study, offer: offer, page: page)),
    ),
    border: offer.offering == Offering.worn ? StudyColors.of(context).accent : null,
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        SizedBox(
          height: _art,
          child: LayoutBuilder(
            builder: (context, box) =>
                OfferArt(study: study, offer: offer, size: Size(box.maxWidth, _art)),
          ),
        ),
        Padding(
          padding: const EdgeInsets.fromLTRB(Space.s3, Space.s2, Space.s3, Space.s3),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                offer.name,
                style: Theme.of(context).textTheme.titleSmall,
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
              ),
              _state(context, offer),
            ],
          ),
        ),
      ],
    ),
  );

  Widget _state(BuildContext context, ShopOffer offer) {
    final c = StudyColors.of(context);
    final text = Theme.of(context).textTheme;
    return switch (offer.offering) {
      Offering.worn => Text('em uso', style: text.bodySmall!.copyWith(color: c.success)),
      Offering.owned => Text('seu', style: text.bodySmall),
      Offering.forSale => Row(
        spacing: Space.s1,
        children: [
          StudyIcon(Glyph.coin, size: 14, color: c.category(3).solid),
          Text('${offer.price}', style: text.bodySmall),
        ],
      ),
    };
  }
}
