import 'dart:async';

import 'package:material_ui/material_ui.dart';

import '../../bridge/api/shop.dart';
import '../../shared/coins.dart';
import '../../shared/loaded.dart';
import '../../shared/panel.dart';
import '../../shared/study.dart';
import '../../theme/icons.dart';
import '../../theme/tokens.dart';
import 'offer_art.dart';
import 'offer_sheet.dart';

/// Loja: o check-in do dia e uma prateleira para cada parte da aparência.
class ShopScreen extends StatelessWidget {
  const ShopScreen({required this.study, super.key});

  final Study study;

  static const _aisles = {
    Aisle.sets: 'Conjuntos',
    Aisle.themes: 'Temas',
    Aisle.pets: 'Pets',
    Aisle.clocks: 'Relógios do foco',
    Aisle.backdrops: 'Fundos de Hoje',
    Aisle.accessories: 'Acessórios',
  };

  @override
  Widget build(BuildContext context) => Loaded(
    study: study,
    load: () => study.core.shop(now: study.now),
    builder: (context, page) => StudyPage(
      title: 'Loja',
      action: Coins(page.balance),
      children: [
        _checkIn(context, page),
        for (final MapEntry(key: aisle, value: name) in _aisles.entries)
          _Shelf(
            study: study,
            page: page,
            name: name,
            wide: aisle == Aisle.sets,
            offers: [...page.offers.where((offer) => offer.aisle == aisle)],
          ),
      ],
    ),
  );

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

class _Shelf extends StatelessWidget {
  const _Shelf({
    required this.study,
    required this.page,
    required this.name,
    required this.wide,
    required this.offers,
  });

  final Study study;
  final ShopPage page;
  final String name;
  final bool wide;
  final List<ShopOffer> offers;

  static const _art = 104.0;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    // Duas linhas de texto sob o desenho, que crescem com a letra do aparelho.
    final height = _art + Space.s4 + MediaQuery.textScalerOf(context).scale(42);
    return Padding(
      padding: const EdgeInsets.only(top: Space.s2, bottom: Space.s3),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Semantics(header: true, child: Text(name, style: text.titleSmall)),
          const SizedBox(height: Space.s2),
          SizedBox(
            height: height,
            // Sai pela borda da página: mostra que há mais para o lado.
            child: OverflowBox(
              maxWidth: MediaQuery.sizeOf(context).width,
              child: ListView.separated(
                scrollDirection: Axis.horizontal,
                padding: const EdgeInsets.symmetric(horizontal: Space.s4),
                itemCount: offers.length,
                separatorBuilder: (_, _) => const SizedBox(width: Space.s2),
                itemBuilder: (context, index) => _card(context, offers[index]),
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _card(BuildContext context, ShopOffer offer) {
    final c = StudyColors.of(context);
    final text = Theme.of(context).textTheme;
    final width = wide ? 200.0 : 136.0;
    return MergeSemantics(
      child: Semantics(
        button: true,
        child: SizedBox(
          width: width,
          child: Material(
            color: c.card,
            borderRadius: BorderRadius.circular(c.cardRadius),
            clipBehavior: Clip.antiAlias,
            child: InkWell(
              onTap: () => unawaited(
                showSheet<void>(
                  context,
                  (context) => OfferSheet(study: study, offer: offer, page: page),
                ),
              ),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  SizedBox(
                    height: _art,
                    child: OfferArt(study: study, offer: offer, size: Size(width, _art)),
                  ),
                  Expanded(
                    child: Padding(
                      padding: const EdgeInsets.symmetric(horizontal: Space.s3),
                      child: Column(
                        mainAxisAlignment: MainAxisAlignment.center,
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text(
                            offer.name,
                            style: text.titleSmall,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                          ),
                          _state(context, offer),
                        ],
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }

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
