// Dart binding (template)
// Note: For production use AVSE binding instead of direct ARS binding.

import 'dart:ffi';
import 'package:ffi/ffi.dart';

typedef _NativeAvsHandleIntent = Pointer<Utf8> Function(Pointer<Utf8>);
typedef _DartAvsHandleIntent = Pointer<Utf8> Function(Pointer<Utf8>);

class ArsRuntime {
  late final DynamicLibrary _lib;
  late final _DartAvsHandleIntent _handle;

  ArsRuntime._();
  static ArsRuntime? _instance;
  static ArsRuntime get instance => _instance ??= ArsRuntime._init();

  factory ArsRuntime._init() {
    final r = ArsRuntime._();
    r._lib = DynamicLibrary.open(_libPath());
    r._handle = r._lib
        .lookupFunction<_NativeAvsHandleIntent, _DartAvsHandleIntent>('avs_handle_intent');
    return r;
  }

  String call(String srfn) {
    final ptr = srfn.toNativeUtf8();
    try {
      final outPtr = _handle(ptr);
      return outPtr.toDartString();
    } finally {
      malloc.free(ptr);
    }
  }

  static String _libPath() {
    return 'avse.dll';
  }
}
