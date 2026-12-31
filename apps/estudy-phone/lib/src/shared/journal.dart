import '../bridge/api.dart';

/// Registro do app em arquivo: só o tipo do erro e o lugar, nunca a mensagem, que pode ter o
/// texto da pessoa.
abstract final class Journal {
  static Core? _core;

  static final _place = RegExp(r'package:estudy_phone/([\w/.]+:\d+)');

  /// O pacote sai sem os nomes; `flutter symbolize` traduz os endereços com o arquivo guardado
  /// ao compilar.
  static final _address = RegExp(r'virt ([0-9a-f]+)');

  /// Passa a gravar no núcleo aberto.
  static void start(Core core) => _core = core;

  static void stop() => _core = null;

  static void screen(String name) => _core?.noteScreen(screen: name).ignore();

  /// O que o núcleo recusou já foi anotado por ele.
  static void failure(Object error, StackTrace? stack) {
    if (error is Failure) return;
    final text = '$stack';
    final place =
        _place.firstMatch(text)?.group(1) ??
        [for (final frame in _address.allMatches(text).take(6)) frame.group(1)].join(' ');
    _core?.noteFailure(kind: '${error.runtimeType}', place: place).ignore();
  }
}
