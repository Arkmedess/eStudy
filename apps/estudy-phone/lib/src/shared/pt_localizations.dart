import 'package:cupertino_ui/cupertino_ui.dart'
    show CupertinoLocalizations, DefaultCupertinoLocalizations;
import 'package:flutter/foundation.dart';
import 'package:material_ui/material_ui.dart';

/// Os poucos textos do Flutter que aparecem no app, em português.
///
/// O `flutter_localizations` traria dezenas de idiomas e o `intl` para traduzir estas palavras.
class PtLocalizations extends DefaultMaterialLocalizations {
  const PtLocalizations();

  static const List<LocalizationsDelegate<Object?>> delegates = [
    _PtDelegate(),
    _CupertinoDelegate(),
    DefaultWidgetsLocalizations.delegate,
  ];

  @override
  String get copyButtonLabel => 'Copiar';
  @override
  String get cutButtonLabel => 'Recortar';
  @override
  String get pasteButtonLabel => 'Colar';
  @override
  String get selectAllButtonLabel => 'Selecionar tudo';
  @override
  String get lookUpButtonLabel => 'Pesquisar';
  @override
  String get searchWebButtonLabel => 'Buscar na web';
  @override
  String get shareButtonLabel => 'Compartilhar';
  @override
  String get scanTextButtonLabel => 'Ler texto';
  @override
  String get moreButtonTooltip => 'Mais';
  @override
  String get backButtonTooltip => 'Voltar';
  @override
  String get closeButtonTooltip => 'Fechar';
  @override
  String get modalBarrierDismissLabel => 'Fechar';
  @override
  String get scrimLabel => 'Fundo';
  @override
  String get dialogLabel => 'Janela';
  @override
  String scrimOnTapHint(String modalRouteContentName) => 'Fechar';
  @override
  String tabLabel({required int tabIndex, required int tabCount}) => 'Aba $tabIndex de $tabCount';
}

class _PtDelegate extends LocalizationsDelegate<MaterialLocalizations> {
  const _PtDelegate();

  @override
  bool isSupported(Locale locale) => true;

  @override
  Future<MaterialLocalizations> load(Locale locale) =>
      SynchronousFuture<MaterialLocalizations>(const PtLocalizations());

  @override
  bool shouldReload(_PtDelegate old) => false;
}

/// O `MaterialApp` cobra os textos do iOS para todo idioma; nenhuma tela daqui os mostra.
class _CupertinoDelegate extends LocalizationsDelegate<CupertinoLocalizations> {
  const _CupertinoDelegate();

  @override
  bool isSupported(Locale locale) => true;

  @override
  Future<CupertinoLocalizations> load(Locale locale) => DefaultCupertinoLocalizations.load(locale);

  @override
  bool shouldReload(_CupertinoDelegate old) => false;
}
