import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import '../../bridge/api/cloud.dart';

/// Por que o Drive não atendeu.
enum Refusal {
  offline('Sem internet agora'),
  signedOut('Entre de novo no Google'),
  other('O Google não respondeu como devia');

  const Refusal(this.message);

  final String message;
}

class DriveProblem implements Exception {
  const DriveProblem(this.refusal);

  final Refusal refusal;
}

/// A pasta escondida do eStudy no Drive da pessoa (`appDataFolder`): o app não vê mais nada dela.
///
/// Faz os mesmos pedidos que `apps/estudy-desktop/src/cloud/drive.rs`.
class Drive {
  Drive(this._token, {Uri? base}) : _base = base ?? Uri.https('www.googleapis.com');

  final String _token;
  final Uri _base;
  final _client = HttpClient()..connectionTimeout = const Duration(seconds: 15);

  void close() => _client.close(force: true);

  /// Arquivos da pasta. Um envio interrompido deixa arquivo vazio, que não conta.
  Future<List<CloudFile>> list() async {
    final answer = await _json('GET', '/drive/v3/files', {
      'spaces': 'appDataFolder',
      'pageSize': '100',
      'fields': 'files(id,name,size,md5Checksum,createdTime)',
    });
    return [
      for (final raw in answer['files'] as List<Object?>? ?? const [])
        if (raw
            case {
              'id': final String id,
              'name': final String name,
              'size': final String size,
              'md5Checksum': final String version,
            }
            when size != '0')
          CloudFile(
            id: id,
            name: name,
            version: version,
            created: raw['createdTime'] as String? ?? '',
          ),
    ];
  }

  Future<Uint8List> download(String id) => _send('GET', '/drive/v3/files/$id', {'alt': 'media'});

  /// Troca o arquivo deste aparelho, criando-o na primeira vez.
  Future<void> upload({
    required String? id,
    required String name,
    required List<int> content,
  }) async {
    final target = id ?? await _create(name);
    await _send(
      'PATCH',
      '/upload/drive/v3/files/$target',
      {'uploadType': 'media'},
      type: ContentType.binary,
      body: content,
    );
  }

  Future<String> _create(String name) async {
    final about = jsonEncode({
      'name': name,
      'parents': ['appDataFolder'],
    });
    final answer = await _json(
      'POST',
      '/drive/v3/files',
      {},
      type: ContentType.json,
      body: utf8.encode(about),
    );
    return switch (answer['id']) {
      final String id => id,
      _ => throw const DriveProblem(Refusal.other),
    };
  }

  Future<Map<String, Object?>> _json(
    String method,
    String path,
    Map<String, String> query, {
    ContentType? type,
    List<int>? body,
  }) async {
    final bytes = await _send(method, path, query, type: type, body: body);
    return switch (jsonDecode(utf8.decode(bytes))) {
      final Map<String, Object?> answer => answer,
      _ => throw const DriveProblem(Refusal.other),
    };
  }

  Future<Uint8List> _send(
    String method,
    String path,
    Map<String, String> query, {
    ContentType? type,
    List<int>? body,
  }) async {
    try {
      final url = _base.replace(path: path, queryParameters: query.isEmpty ? null : query);
      final request = await _client.openUrl(method, url);
      request.headers.set(HttpHeaders.authorizationHeader, 'Bearer $_token');
      if (body != null) {
        request
          ..headers.contentType = type
          ..contentLength = body.length
          ..add(body);
      }
      final response = await request.close().timeout(const Duration(seconds: 60));
      final bytes = BytesBuilder(copy: false);
      await response.timeout(const Duration(seconds: 60)).forEach(bytes.add);
      return switch (response.statusCode) {
        >= 200 && < 300 => bytes.takeBytes(),
        401 => throw const DriveProblem(Refusal.signedOut),
        >= 500 || 429 => throw const DriveProblem(Refusal.offline),
        _ => throw const DriveProblem(Refusal.other),
      };
    } on DriveProblem {
      rethrow;
    } on Exception {
      // Rede caída, DNS, tempo esgotado: tentar depois resolve.
      throw const DriveProblem(Refusal.offline);
    }
  }
}
