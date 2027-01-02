import 'dart:async';

import 'package:flutter/gestures.dart';
import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

import '../../bridge/api.dart';
import '../../bridge/api/cloud.dart';
import '../../shared/study.dart';
import 'drive.dart';

/// Em que pé está a sincronização.
sealed class CloudStage {
  const CloudStage();
}

class CloudOff extends CloudStage {
  const CloudOff();
}

class CloudWorking extends CloudStage {
  const CloudWorking();
}

/// A conta tem dados de um aparelho com o eStudy antigo, que ainda não publicou a chave.
class CloudNeedsCode extends CloudStage {
  const CloudNeedsCode([this.problem]);

  /// Por que a chave digitada não serviu.
  final String? problem;
}

class CloudWaitsWifi extends CloudStage {
  const CloudWaitsWifi();
}

class CloudOn extends CloudStage {
  const CloudOn(this.at);

  /// Última troca; nula se ainda não houve nesta vez que o app abriu.
  final DateTime? at;
}

class CloudFailed extends CloudStage {
  const CloudFailed(this.message, {this.signIn = false});

  final String message;
  final bool signIn;
}

/// Troca os dados com os outros aparelhos pela pasta do eStudy no Drive.
///
/// Sem internet nada muda: o banco daqui vale, e a troca espera a próxima vez. Com o app na tela,
/// uma consulta barata diz se há novidade; só então algo é baixado.
class CloudController extends ChangeNotifier with WidgetsBindingObserver {
  CloudController(this.study, {Drive Function(String token)? open}) : _open = open ?? Drive.new {
    WidgetsBinding.instance.addObserver(this);
    GestureBinding.instance.pointerRouter.addGlobalRoute(_used);
    study.edits.addListener(_edited);
    unawaited(_begin());
  }

  static const _onlyWifi = 'only_wifi';

  /// Junta várias gravações seguidas em um envio só.
  static const _afterEdit = Duration(seconds: 3);

  /// O acesso do Google vale uma hora.
  static const _accessLasts = Duration(minutes: 50);

  /// Criar a chave, listar de novo e ler a que valeu; uma volta de sobra.
  static const _keyTries = 4;

  final Study study;
  final Drive Function(String token) _open;

  CloudStage stage = const CloudOff();
  bool wifiOnly = false;

  /// Última chave digitada, para corrigir em vez de digitar de novo.
  String typedCode = '';

  bool _linked = false;
  Timer? _timer;
  bool _disposed = false;
  bool _visible = true;
  int _failures = 0;
  late DateTime _lastUse = study.clock();

  /// A troca em andamento: uma por vez.
  Future<void>? _running;

  /// Sobe a cada mudança daqui; [_sent] é até onde já foi. Ao abrir não se sabe, então confere.
  int _edits = 1;
  int _sent = 0;

  Drive? _drive;
  DateTime? _driveUntil;

  bool get linked => _linked;

  /// A situação em poucas palavras, para a aba Mais.
  String get summary => switch (stage) {
    CloudOff() => 'ligue ao computador e guarde cópias',
    CloudNeedsCode() => 'esperando o outro aparelho',
    CloudWaitsWifi() => 'esperando o Wi-Fi',
    CloudFailed(signIn: true) => 'entre de novo no Google',
    CloudFailed() => 'sem conexão; tenta de novo sozinho',
    CloudWorking() || CloudOn() => 'ligado aos outros aparelhos',
  };

  Core get _core => study.core;

  Duration get _idle => study.clock().difference(_lastUse);

  Future<void> _begin() async {
    try {
      _linked = await _core.cloudFileName() != null;
      if (!_linked || _disposed) return;
      wifiOnly = await study.device.flag(_onlyWifi);
      _show(const CloudOn(null));
      await sync();
    } on Object {
      // Sem a leitura do vínculo a tela Nuvem mostra "desligado" e deixa tentar.
      return;
    }
  }

  void _show(CloudStage next) {
    if (_disposed) return;
    stage = next;
    notifyListeners();
  }

  void _edited() {
    _edits++;
    // Falhando, a próxima tentativa já está marcada.
    if (_linked && _failures == 0) _schedule(_afterEdit);
  }

  /// Quem volta a mexer no app não espera a consulta espaçada de quando ele estava parado.
  void _used(PointerEvent event) {
    if (event is! PointerDownEvent) return;
    final away = _idle;
    _lastUse = study.clock();
    if (_linked && _failures == 0 && away > const Duration(minutes: 3)) _schedule(_afterEdit);
  }

  void _schedule(Duration wait) {
    _timer?.cancel();
    if (!_disposed && _visible) _timer = Timer(wait, sync);
  }

  void _scheduleNext() {
    if (_disposed || !(_linked || stage is CloudNeedsCode)) return;
    final pace = Duration(
      seconds: _core.cloudWait(idleSeconds: _idle.inSeconds.clamp(0, 86400), failures: _failures),
    );
    _schedule(_edits > _sent && _failures == 0 && stage is CloudOn ? _afterEdit : pace);
  }

  /// Entra na conta e começa a trocar.
  Future<void> connect() => _asked(_sync);

  /// Usa a chave digitada.
  Future<void> useCode(String code) => _asked((drive) => _sync(drive, typed: code));

  Future<void> setWifiOnly({required bool value}) async {
    wifiOnly = value;
    notifyListeners();
    await study.device.setFlag(_onlyWifi, value: value);
    if (!value) await sync();
  }

  /// Esquece o vínculo; os dados continuam aqui e no Drive.
  Future<void> leave() async {
    await _running;
    await _core.cloudLeave();
    _timer?.cancel();
    _closeDrive();
    _linked = false;
    _show(const CloudOff());
  }

  /// Troca agora. `asked` é a pessoa tocando no botão: vale mais que "só no Wi-Fi".
  Future<void> sync({bool asked = false}) async {
    if (!_linked && stage is! CloudNeedsCode) return;
    if (asked) return _asked(_sync);
    if (_running != null) return;
    await _keep(_look());
  }

  /// A pessoa pediu: espera a consulta em andamento e mostra que está trabalhando.
  Future<void> _asked(Future<void> Function(Drive drive) action) async {
    await _running;
    if (_disposed || _running != null) return;
    _show(const CloudWorking());
    await _keep(_work(action, ask: true));
  }

  Future<void> _keep(Future<void> work) async {
    _timer?.cancel();
    await (_running = work);
    _running = null;
    _scheduleNext();
  }

  /// Consulta sem pedido: a tela não muda enquanto ela roda.
  Future<void> _look() async {
    // Antes da rede: mesmo sem internet, a hora do que mudou aqui fica certa.
    if (_linked && _edits > _sent) await _core.cloudNote().catchError((Object _) {});
    if (wifiOnly && await study.device.metered()) return _show(const CloudWaitsWifi());
    await _work(_sync, ask: false);
  }

  Future<void> _work(Future<void> Function(Drive drive) action, {required bool ask}) async {
    try {
      try {
        await action(await _access(ask: ask));
      } on DriveProblem catch (problem) {
        // O acesso guardado pode ter sido retirado antes de vencer: vale pedir outro uma vez.
        if (problem.refusal != Refusal.signedOut) rethrow;
        _closeDrive();
        await action(await _access(ask: ask));
      }
    } on Object catch (error) {
      _failures++;
      _closeDrive();
      _show(_failure(error));
    }
  }

  /// O Drive já aberto, ou um novo quando o acesso venceu.
  Future<Drive> _access({required bool ask}) async {
    final now = study.clock();
    if (_drive case final drive? when now.isBefore(_driveUntil!)) return drive;
    _closeDrive();
    final drive = _open(await study.device.driveToken(ask: ask));
    _driveUntil = now.add(_accessLasts);
    return _drive = drive;
  }

  void _closeDrive() {
    _drive?.close();
    _drive = null;
  }

  static CloudFailed _failure(Object error) => switch (error) {
    PlatformException(code: 'signed_out') || DriveProblem(refusal: Refusal.signedOut) =>
      CloudFailed(Refusal.signedOut.message, signIn: true),
    PlatformException(code: 'not_ready') => const CloudFailed(
      'O Google ainda não reconhece esta versão do eStudy',
      signIn: true,
    ),
    PlatformException() => CloudFailed(Refusal.offline.message),
    DriveProblem(:final refusal) => CloudFailed(refusal.message),
    _ => CloudFailed(explain(error)),
  };

  /// Acerta a chave da conta e troca os dados.
  Future<void> _sync(Drive drive, {String? typed}) async {
    var (files, plan) = await _agree(drive);
    if (plan.step == CloudKeyStep.ask && typed != null) {
      try {
        await _core.cloudStart(code: typed, sample: await drive.download(plan.file!.id));
      } on Failure catch (failure) {
        if (failure.kind != FailureKind.invalid) rethrow;
        return _show(CloudNeedsCode(explain(failure)));
      }
      _linked = true;
      (files, plan) = await _agree(drive);
    }
    if (plan.step != CloudKeyStep.ask) return _exchange(drive, files, plan.others);
    _failures = 0;
    // Repetir a consulta não apaga o motivo que a pessoa está lendo.
    if (stage is! CloudNeedsCode) _show(const CloudNeedsCode());
  }

  /// Deixa este aparelho com a chave da conta; termina em `ask` quando só o outro a tem.
  Future<(List<CloudFile>, CloudKeyPlan)> _agree(Drive drive) async {
    for (var tries = 0; tries < _keyTries; tries++) {
      final files = await drive.list();
      final plan = await _core.cloudKeyStep(files: files);
      switch (plan.step) {
        case CloudKeyStep.settled || CloudKeyStep.ask:
          return (files, plan);
        case CloudKeyStep.publish:
          await drive.upload(id: null, name: plan.name, content: plan.content);
        case CloudKeyStep.read:
          final file = plan.file!;
          final content = await drive.download(file.id);
          if (await _core.cloudTakeKey(file: file, content: content)) _edits++;
          _linked = true;
      }
    }
    throw const DriveProblem(Refusal.offline);
  }

  /// Lê os outros aparelhos e publica este.
  Future<void> _exchange(Drive drive, List<CloudFile> files, int others) async {
    var (changed, complete) = (false, true);
    Failure? unread;
    for (final file in await _core.cloudNews(files: files)) {
      final content = await drive.download(file.id);
      try {
        final news = await _core.cloudReceive(file: file, content: content);
        changed = news.changed || changed;
        complete = news.complete && complete;
      } on Failure catch (failure) {
        // Um aparelho com problema não impede a troca com os outros.
        unread = failure;
      }
    }
    // Antes de contar o problema: o outro aparelho pode estar esperando por este arquivo.
    await _publish(drive, files);
    if (changed && !_disposed) study.refresh();
    if (unread != null && others <= 1) throw unread;
    _failures = complete && unread == null ? 0 : _failures + 1;
    _show(CloudOn(study.clock()));
  }

  Future<void> _publish(Drive drive, List<CloudFile> files) async {
    final name = await _core.cloudFileName();
    final mine = files.where((file) => file.name == name).firstOrNull;
    // Montar o arquivo lê o banco inteiro: só vale a pena quando algo mudou aqui.
    if (name == null || (mine != null && _edits == _sent)) return;
    final edits = _edits;
    final outgoing = await _core.cloudOutgoing(missing: mine == null);
    if (outgoing != null) {
      await drive.upload(id: mine?.id, name: name, content: outgoing.content);
      await _core.cloudSent(digest: outgoing.digest);
    }
    _sent = edits;
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.resumed) {
      _visible = true;
      _lastUse = study.clock();
      if (_linked || stage is CloudNeedsCode) _schedule(const Duration(seconds: 1));
    } else if (state == AppLifecycleState.paused) {
      _visible = false;
      _timer?.cancel();
      // O Android costuma dar alguns segundos: aproveita para mandar o que acabou de mudar.
      if (_linked && _edits > _sent) unawaited(sync());
    }
  }

  @override
  void dispose() {
    _disposed = true;
    WidgetsBinding.instance.removeObserver(this);
    GestureBinding.instance.pointerRouter.removeGlobalRoute(_used);
    study.edits.removeListener(_edited);
    _timer?.cancel();
    _closeDrive();
    super.dispose();
  }
}
