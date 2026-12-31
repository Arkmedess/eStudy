import 'package:flutter/services.dart';

/// O que só o Android sabe fazer; `MainActivity.kt` responde.
class Device {
  const Device();

  static const _channel = MethodChannel('estudy/device');

  /// Pasta privada do app; dispensa o pacote `path_provider`.
  Future<String> filesDir() async => (await _channel.invokeMethod<String>('filesDir'))!;

  /// Mostra a contagem na tela de bloqueio e avisa quando `end` chegar, mesmo com o app fechado.
  ///
  /// `false` quando a pessoa desligou os avisos do eStudy.
  Future<bool> countDown({
    required DateTime end,
    required String title,
    required String doneTitle,
    required String doneText,
  }) async =>
      await _channel.invokeMethod<bool>('countDown', {
        'end': end.millisecondsSinceEpoch,
        'title': title,
        'doneTitle': doneTitle,
        'doneText': doneText,
      }) ??
      true;

  /// Tira a contagem e o aviso.
  Future<void> stopCountDown() => _channel.invokeMethod('stopCountDown');

  /// Toca em laço, mesmo com a tela apagada, o trecho em `path` (i16 mono 32 kHz).
  ///
  /// Chamar de novo troca o som ou o volume (0 a 100). Exige o app visível para começar.
  Future<void> playSound({required String path, required int volume}) =>
      _channel.invokeMethod('playSound', {'path': path, 'volume': volume});

  Future<void> stopSound() => _channel.invokeMethod('stopSound');

  /// Copia um arquivo do app para onde a pessoa escolher, até no Drive. `false` se ela desistiu.
  Future<bool> saveOutside({required String path, required String name}) async =>
      await _channel.invokeMethod<bool>('saveOutside', {'path': path, 'name': name}) ?? false;

  /// Traz um arquivo escolhido pela pessoa e devolve onde ele ficou; nulo se ela desistiu.
  Future<String?> pickFile() => _channel.invokeMethod<String>('pickFile');

  /// Autorização da pasta do eStudy no Drive. Só abre a tela do Google com `ask`.
  ///
  /// Lança [PlatformException] com código `signed_out`, `not_ready` ou `offline`.
  Future<String> driveToken({required bool ask}) async =>
      (await _channel.invokeMethod<String>('driveToken', {'ask': ask}))!;

  /// A internet de agora gasta o plano de dados.
  Future<bool> metered() async => await _channel.invokeMethod<bool>('metered') ?? false;

  /// Escolhas deste aparelho, que não vão para o computador.
  Future<bool> flag(String name) async =>
      await _channel.invokeMethod<bool>('flag', {'name': name}) ?? false;

  Future<void> setFlag(String name, {required bool value}) =>
      _channel.invokeMethod('setFlag', {'name': name, 'value': value});

  /// Número guardado neste aparelho; zero se nunca foi.
  Future<int> number(String name) async =>
      await _channel.invokeMethod<int>('number', {'name': name}) ?? 0;

  Future<void> setNumber(String name, int value) =>
      _channel.invokeMethod('setNumber', {'name': name, 'value': value});
}
