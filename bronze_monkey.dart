// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

// Generated from the Rust types. Do not edit by hand. Run: UPDATE_BINDINGS=1 cargo test bindings
// ignore_for_file: type=lint

import 'dart:typed_data';

T? _optional<T>(Object? value, T Function(Object value) read) =>
    value == null ? null : read(value);

enum DeviceType {
  any(0),
  unity(1),
  iphone(2),
  flash(3),
  android(4),
  native(5),
  palm(6),
  server(7);

  final int value;
  const DeviceType(this.value);

  static DeviceType fromValue(int value) => switch (value) {
    0 => any,
    1 => unity,
    2 => iphone,
    3 => flash,
    4 => android,
    5 => native,
    6 => palm,
    7 => server,
    _ => throw FormatException('No DeviceType has the value $value'),
  };
}

final class BMAddress {
  final String address;
  final int unreliablePort;
  final int reliablePort;

  const BMAddress({
    required this.address,
    required this.unreliablePort,
    required this.reliablePort,
  });

  BMAddress.fromMap(Map map)
    : address = map['address'] as String,
      unreliablePort = map['unreliable_port'] as int,
      reliablePort = map['reliable_port'] as int;

  Map<String, Object?> toMap() => {
    'address': address,
    'unreliable_port': unreliablePort,
    'reliable_port': reliablePort,
  };
}

final class DeviceCore {
  final String deviceId;
  final String deviceName;
  final DeviceType deviceType;
  final BMAddress? address;

  const DeviceCore({
    required this.deviceId,
    required this.deviceName,
    required this.deviceType,
    this.address,
  });

  DeviceCore.fromMap(Map map)
    : deviceId = map['device_id'] as String,
      deviceName = map['device_name'] as String,
      deviceType = DeviceType.fromValue(map['device_type'] as int),
      address = _optional(map['address'], (value) => BMAddress.fromMap(value as Map));

  Map<String, Object?> toMap() => {
    'device_id': deviceId,
    'device_name': deviceName,
    'device_type': deviceType.value,
    'address': address?.toMap(),
  };
}

final class EngineConfig {
  /// This can be used for games or controllers with a built-in server.
  /// A server device must always serve, no matter what.
  final bool server;

  /// Whether the engine opens game sessions itself once a game acknowledges
  /// the connection. Needs a screen, since it asks for a control scheme.
  final bool opensSessions;
  final bool gyroscope;
  final bool orientation;
  final int screenWidth;
  final int screenHeight;

  /// Whether a registry lets devices in without being asked.
  final bool approvesRegistrations;

  /// Whether the caller has an unreliable path it can write to. Leaving this
  /// false means every message comes back framed for a stream, which every
  /// peer accepts. It says nothing about owning a socket: a transport that
  /// relays to one elsewhere still has the path.
  final bool datagrams;
  final int maxChunkBytes;

  const EngineConfig({
    this.server = false,
    this.opensSessions = true,
    this.gyroscope = false,
    this.orientation = false,
    this.screenWidth = 0,
    this.screenHeight = 0,
    this.approvesRegistrations = true,
    this.datagrams = false,
    this.maxChunkBytes = 65535,
  });

  EngineConfig.fromMap(Map map)
    : server = map['server'] as bool,
      opensSessions = map['opens_sessions'] as bool,
      gyroscope = map['gyroscope'] as bool,
      orientation = map['orientation'] as bool,
      screenWidth = map['screen_width'] as int,
      screenHeight = map['screen_height'] as int,
      approvesRegistrations = map['approves_registrations'] as bool,
      datagrams = map['datagrams'] as bool,
      maxChunkBytes = map['max_chunk_bytes'] as int;

  Map<String, Object?> toMap() => {
    'server': server,
    'opens_sessions': opensSessions,
    'gyroscope': gyroscope,
    'orientation': orientation,
    'screen_width': screenWidth,
    'screen_height': screenHeight,
    'approves_registrations': approvesRegistrations,
    'datagrams': datagrams,
    'max_chunk_bytes': maxChunkBytes,
  };
}

/// What a transport knows about bytes it just received.
///
/// Every field is optional: a transport that carries no addressing of its own
/// has nothing to say and leaves them all out.
final class Arrival {
  final String? source;
  final bool datagram;
  final int? nowMs;

  const Arrival({
    this.source,
    this.datagram = false,
    this.nowMs,
  });

  Arrival.fromMap(Map map)
    : source = map['source'] as String?,
      datagram = map['datagram'] as bool,
      nowMs = map['now_ms'] as int?;

  Map<String, Object?> toMap() => {
    'source': source,
    'datagram': datagram,
    'now_ms': nowMs,
  };
}

enum ChannelType {
  broadcast(0),
  acceleration(1),
  touch(2),
  message(3),
  string(4),
  bytes(5),
  gyro(6),
  orientation(7),
  dpad(8);

  final int value;
  const ChannelType(this.value);

  static ChannelType fromValue(int value) => switch (value) {
    0 => broadcast,
    1 => acceleration,
    2 => touch,
    3 => message,
    4 => string,
    5 => bytes,
    6 => gyro,
    7 => orientation,
    8 => dpad,
    _ => throw FormatException('No ChannelType has the value $value'),
  };
}

enum Reliability {
  unreliable(0),
  reliableUnordered(1),
  reliableOrdered(2);

  final int value;
  const Reliability(this.value);

  static Reliability fromValue(int value) => switch (value) {
    0 => unreliable,
    1 => reliableUnordered,
    2 => reliableOrdered,
    _ => throw FormatException('No Reliability has the value $value'),
  };
}

sealed class Value {
  const Value();

  factory Value.fromMap(Map map) => switch (map.keys.single) {
    'String' => StringValue(map['String'] as String),
    'Bool' => BoolValue(map['Bool'] as bool),
    'I16' => I16Value(map['I16'] as int),
    'U16' => U16Value(map['U16'] as int),
    'I32' => I32Value(map['I32'] as int),
    'U32' => U32Value(map['U32'] as int),
    'F32' => F32Value(map['F32'] as double),
    'F64' => F64Value(map['F64'] as double),
    'Object' => ObjectValue(BMObject.fromMap(map['Object'] as Map)),
    final other => throw FormatException('No Value is called $other'),
  };

  Map<String, Object?> toMap();
}

final class StringValue extends Value {
  final String value;

  const StringValue(this.value);

  @override
  Map<String, Object?> toMap() => {'String': value};
}

final class BoolValue extends Value {
  final bool value;

  const BoolValue(this.value);

  @override
  Map<String, Object?> toMap() => {'Bool': value};
}

final class I16Value extends Value {
  final int value;

  const I16Value(this.value);

  @override
  Map<String, Object?> toMap() => {'I16': value};
}

final class U16Value extends Value {
  final int value;

  const U16Value(this.value);

  @override
  Map<String, Object?> toMap() => {'U16': value};
}

final class I32Value extends Value {
  final int value;

  const I32Value(this.value);

  @override
  Map<String, Object?> toMap() => {'I32': value};
}

final class U32Value extends Value {
  final int value;

  const U32Value(this.value);

  @override
  Map<String, Object?> toMap() => {'U32': value};
}

final class F32Value extends Value {
  final double value;

  const F32Value(this.value);

  @override
  Map<String, Object?> toMap() => {'F32': value};
}

final class F64Value extends Value {
  final double value;

  const F64Value(this.value);

  @override
  Map<String, Object?> toMap() => {'F64': value};
}

final class ObjectValue extends Value {
  final BMObject value;

  const ObjectValue(this.value);

  @override
  Map<String, Object?> toMap() => {'Object': value.toMap()};
}

final class BMArray {
  final List<Value> items;

  const BMArray({
    required this.items,
  });

  BMArray.fromMap(Map map)
    : items = [for (final item in map['items'] as List) Value.fromMap(item as Map)];

  Map<String, Object?> toMap() => {
    'items': items.map((item) => item.toMap()).toList(),
  };
}

final class BMRegistryInfo {
  final int slotId;
  final String appId;
  final int? currentPlayers;
  final int? maxPlayers;
  final DeviceCore device;
  final BMAddress deviceAddress;

  const BMRegistryInfo({
    required this.slotId,
    required this.appId,
    this.currentPlayers,
    this.maxPlayers,
    required this.device,
    required this.deviceAddress,
  });

  BMRegistryInfo.fromMap(Map map)
    : slotId = map['slot_id'] as int,
      appId = map['app_id'] as String,
      currentPlayers = map['current_players'] as int?,
      maxPlayers = map['max_players'] as int?,
      device = DeviceCore.fromMap(map['device'] as Map),
      deviceAddress = BMAddress.fromMap(map['device_address'] as Map);

  Map<String, Object?> toMap() => {
    'slot_id': slotId,
    'app_id': appId,
    'current_players': currentPlayers,
    'max_players': maxPlayers,
    'device': device.toMap(),
    'device_address': deviceAddress.toMap(),
  };
}

final class Acceleration {
  final double x;
  final double y;
  final double z;

  const Acceleration({
    required this.x,
    required this.y,
    required this.z,
  });

  Acceleration.fromMap(Map map)
    : x = map['x'] as double,
      y = map['y'] as double,
      z = map['z'] as double;

  Map<String, Object?> toMap() => {
    'x': x,
    'y': y,
    'z': z,
  };
}

enum TouchState {
  began(1),
  moved(2),
  stationary(3),
  ended(4),
  cancelled(5);

  final int value;
  const TouchState(this.value);

  static TouchState fromValue(int value) => switch (value) {
    1 => began,
    2 => moved,
    3 => stationary,
    4 => ended,
    5 => cancelled,
    _ => throw FormatException('No TouchState has the value $value'),
  };
}

final class Touch {
  final int id;
  final double x;
  final double y;
  final int screenWidth;
  final int screenHeight;
  final TouchState state;

  const Touch({
    required this.id,
    required this.x,
    required this.y,
    required this.screenWidth,
    required this.screenHeight,
    required this.state,
  });

  Touch.fromMap(Map map)
    : id = map['id'] as int,
      x = map['x'] as double,
      y = map['y'] as double,
      screenWidth = map['screen_width'] as int,
      screenHeight = map['screen_height'] as int,
      state = TouchState.fromValue(map['state'] as int);

  Map<String, Object?> toMap() => {
    'id': id,
    'x': x,
    'y': y,
    'screen_width': screenWidth,
    'screen_height': screenHeight,
    'state': state.value,
  };
}

final class TouchSet {
  final List<Touch> touches;

  const TouchSet({
    required this.touches,
  });

  TouchSet.fromMap(Map map)
    : touches = [for (final item in map['touches'] as List) Touch.fromMap(item as Map)];

  Map<String, Object?> toMap() => {
    'touches': touches.map((item) => item.toMap()).toList(),
  };
}

final class AckPacket {
  final DeviceCore device;
  final BMAddress deviceAddress;

  const AckPacket({
    required this.device,
    required this.deviceAddress,
  });

  AckPacket.fromMap(Map map)
    : device = DeviceCore.fromMap(map['device'] as Map),
      deviceAddress = BMAddress.fromMap(map['device_address'] as Map);

  Map<String, Object?> toMap() => {
    'device': device.toMap(),
    'device_address': deviceAddress.toMap(),
  };
}

final class Ping {
  final String deviceId;
  final BMAddress address;

  const Ping({
    required this.deviceId,
    required this.address,
  });

  Ping.fromMap(Map map)
    : deviceId = map['device_id'] as String,
      address = BMAddress.fromMap(map['address'] as Map);

  Map<String, Object?> toMap() => {
    'device_id': deviceId,
    'address': address.toMap(),
  };
}

final class StringLiteral {
  final String value;

  const StringLiteral({
    required this.value,
  });

  StringLiteral.fromMap(Map map)
    : value = map['value'] as String;

  Map<String, Object?> toMap() => {
    'value': value,
  };
}

final class BMByteChunk {
  final String setId;
  final int startByte;
  final int chunkSize;
  final int totalSize;
  final Uint8List data;

  const BMByteChunk({
    required this.setId,
    required this.startByte,
    required this.chunkSize,
    required this.totalSize,
    required this.data,
  });

  BMByteChunk.fromMap(Map map)
    : setId = map['set_id'] as String,
      startByte = map['start_byte'] as int,
      chunkSize = map['chunk_size'] as int,
      totalSize = map['total_size'] as int,
      data = map['data'] as Uint8List;

  Map<String, Object?> toMap() => {
    'set_id': setId,
    'start_byte': startByte,
    'chunk_size': chunkSize,
    'total_size': totalSize,
    'data': data,
  };
}

final class BMGyro {
  final double x;
  final double y;
  final double z;

  const BMGyro({
    required this.x,
    required this.y,
    required this.z,
  });

  BMGyro.fromMap(Map map)
    : x = map['x'] as double,
      y = map['y'] as double,
      z = map['z'] as double;

  Map<String, Object?> toMap() => {
    'x': x,
    'y': y,
    'z': z,
  };
}

final class Orientation {
  final double x;
  final double y;
  final double z;
  final double w;

  const Orientation({
    required this.x,
    required this.y,
    required this.z,
    required this.w,
  });

  Orientation.fromMap(Map map)
    : x = map['x'] as double,
      y = map['y'] as double,
      z = map['z'] as double,
      w = map['w'] as double;

  Map<String, Object?> toMap() => {
    'x': x,
    'y': y,
    'z': z,
    'w': w,
  };
}

final class DPadUpdate {
  final int x;
  final int y;

  const DPadUpdate({
    required this.x,
    required this.y,
  });

  DPadUpdate.fromMap(Map map)
    : x = map['x'] as int,
      y = map['y'] as int;

  Map<String, Object?> toMap() => {
    'x': x,
    'y': y,
  };
}

final class BMInvoke {
  final int id;
  final String method;
  final String? returnMethod;
  final List<Value> params;

  const BMInvoke({
    required this.id,
    required this.method,
    this.returnMethod,
    required this.params,
  });

  BMInvoke.fromMap(Map map)
    : id = map['id'] as int,
      method = map['method'] as String,
      returnMethod = map['return_method'] as String?,
      params = [for (final item in map['params'] as List) Value.fromMap(item as Map)];

  Map<String, Object?> toMap() => {
    'id': id,
    'method': method,
    'return_method': returnMethod,
    'params': params.map((item) => item.toMap()).toList(),
  };
}

sealed class BMObject {
  const BMObject();

  factory BMObject.fromMap(Map map) => switch (map.keys.single) {
    'BMArray' => BMArrayObject(BMArray.fromMap(map['BMArray'] as Map)),
    'BMAddress' => BMAddressObject(BMAddress.fromMap(map['BMAddress'] as Map)),
    'BMRegistryInfo' => BMRegistryInfoObject(BMRegistryInfo.fromMap(map['BMRegistryInfo'] as Map)),
    'Acceleration' => AccelerationObject(Acceleration.fromMap(map['Acceleration'] as Map)),
    'TouchSet' => TouchSetObject(TouchSet.fromMap(map['TouchSet'] as Map)),
    'AckPacket' => AckPacketObject(AckPacket.fromMap(map['AckPacket'] as Map)),
    'Ping' => PingObject(Ping.fromMap(map['Ping'] as Map)),
    'StringLiteral' => StringLiteralObject(StringLiteral.fromMap(map['StringLiteral'] as Map)),
    'Shake' => const ShakeObject(),
    'BMByteChunk' => BMByteChunkObject(BMByteChunk.fromMap(map['BMByteChunk'] as Map)),
    'BMGyro' => BMGyroObject(BMGyro.fromMap(map['BMGyro'] as Map)),
    'Orientation' => OrientationObject(Orientation.fromMap(map['Orientation'] as Map)),
    'DPadUpdate' => DPadUpdateObject(DPadUpdate.fromMap(map['DPadUpdate'] as Map)),
    'BMInvoke' => BMInvokeObject(BMInvoke.fromMap(map['BMInvoke'] as Map)),
    'BMParameter' => BMParameterObject(Value.fromMap(map['BMParameter'] as Map)),
    final other => throw FormatException('No BMObject is called $other'),
  };

  Map<String, Object?> toMap();
}

final class BMArrayObject extends BMObject {
  final BMArray value;

  const BMArrayObject(this.value);

  @override
  Map<String, Object?> toMap() => {'BMArray': value.toMap()};
}

final class BMAddressObject extends BMObject {
  final BMAddress value;

  const BMAddressObject(this.value);

  @override
  Map<String, Object?> toMap() => {'BMAddress': value.toMap()};
}

final class BMRegistryInfoObject extends BMObject {
  final BMRegistryInfo value;

  const BMRegistryInfoObject(this.value);

  @override
  Map<String, Object?> toMap() => {'BMRegistryInfo': value.toMap()};
}

final class AccelerationObject extends BMObject {
  final Acceleration value;

  const AccelerationObject(this.value);

  @override
  Map<String, Object?> toMap() => {'Acceleration': value.toMap()};
}

final class TouchSetObject extends BMObject {
  final TouchSet value;

  const TouchSetObject(this.value);

  @override
  Map<String, Object?> toMap() => {'TouchSet': value.toMap()};
}

final class AckPacketObject extends BMObject {
  final AckPacket value;

  const AckPacketObject(this.value);

  @override
  Map<String, Object?> toMap() => {'AckPacket': value.toMap()};
}

final class PingObject extends BMObject {
  final Ping value;

  const PingObject(this.value);

  @override
  Map<String, Object?> toMap() => {'Ping': value.toMap()};
}

final class StringLiteralObject extends BMObject {
  final StringLiteral value;

  const StringLiteralObject(this.value);

  @override
  Map<String, Object?> toMap() => {'StringLiteral': value.toMap()};
}

final class ShakeObject extends BMObject {
  const ShakeObject();

  @override
  Map<String, Object?> toMap() => {'Shake': null};
}

final class BMByteChunkObject extends BMObject {
  final BMByteChunk value;

  const BMByteChunkObject(this.value);

  @override
  Map<String, Object?> toMap() => {'BMByteChunk': value.toMap()};
}

final class BMGyroObject extends BMObject {
  final BMGyro value;

  const BMGyroObject(this.value);

  @override
  Map<String, Object?> toMap() => {'BMGyro': value.toMap()};
}

final class OrientationObject extends BMObject {
  final Orientation value;

  const OrientationObject(this.value);

  @override
  Map<String, Object?> toMap() => {'Orientation': value.toMap()};
}

final class DPadUpdateObject extends BMObject {
  final DPadUpdate value;

  const DPadUpdateObject(this.value);

  @override
  Map<String, Object?> toMap() => {'DPadUpdate': value.toMap()};
}

final class BMInvokeObject extends BMObject {
  final BMInvoke value;

  const BMInvokeObject(this.value);

  @override
  Map<String, Object?> toMap() => {'BMInvoke': value.toMap()};
}

final class BMParameterObject extends BMObject {
  final Value value;

  const BMParameterObject(this.value);

  @override
  Map<String, Object?> toMap() => {'BMParameter': value.toMap()};
}

enum TouchPhase {
  began(1),
  moved(2),
  ended(4),
  cancelled(5);

  final int value;
  const TouchPhase(this.value);

  static TouchPhase fromValue(int value) => switch (value) {
    1 => began,
    2 => moved,
    4 => ended,
    5 => cancelled,
    _ => throw FormatException('No TouchPhase has the value $value'),
  };
}

sealed class TouchInput {
  const TouchInput();

  factory TouchInput.fromMap(Map map) => switch (map['type']) {
    'Pointer' => PointerInput.fromMap(map),
    'CancelAll' => const CancelAllInput(),
    final other => throw FormatException('No TouchInput is called $other'),
  };

  Map<String, Object?> toMap();
}

final class PointerInput extends TouchInput {
  final int id;
  final double x;
  final double y;
  final TouchPhase phase;
  final int screenWidth;
  final int screenHeight;

  const PointerInput({
    required this.id,
    required this.x,
    required this.y,
    required this.phase,
    required this.screenWidth,
    required this.screenHeight,
  });

  PointerInput.fromMap(Map map)
    : id = map['id'] as int,
      x = map['x'] as double,
      y = map['y'] as double,
      phase = TouchPhase.fromValue(map['phase'] as int),
      screenWidth = map['screen_width'] as int,
      screenHeight = map['screen_height'] as int;

  @override
  Map<String, Object?> toMap() => {
    'type': 'Pointer',
    'id': id,
    'x': x,
    'y': y,
    'phase': phase.value,
    'screen_width': screenWidth,
    'screen_height': screenHeight,
  };
}

final class CancelAllInput extends TouchInput {
  const CancelAllInput();

  @override
  Map<String, Object?> toMap() => {
    'type': 'CancelAll',
  };
}

enum Sensor {
  touch(0),
  accel(1),
  gyro(2),
  orientation(3);

  final int value;
  const Sensor(this.value);

  static Sensor fromValue(int value) => switch (value) {
    0 => touch,
    1 => accel,
    2 => gyro,
    3 => orientation,
    _ => throw FormatException('No Sensor has the value $value'),
  };
}

enum ControlMode {
  game(0),
  text(1),
  nav(2),
  wait(3);

  final int value;
  const ControlMode(this.value);

  static ControlMode fromValue(int value) => switch (value) {
    0 => game,
    1 => text,
    2 => nav,
    3 => wait,
    _ => throw FormatException('No ControlMode has the value $value'),
  };
}

final class Screen {
  final int width;
  final int height;

  const Screen({
    required this.width,
    required this.height,
  });

  Screen.fromMap(Map map)
    : width = map['width'] as int,
      height = map['height'] as int;

  Map<String, Object?> toMap() => {
    'width': width,
    'height': height,
  };
}

/// A rectangle in design pixels, which is what a game thinks in. Normalised to
/// the fractions the wire carries when the object is added.
final class Rect {
  final double left;
  final double top;
  final double width;
  final double height;

  const Rect({
    required this.left,
    required this.top,
    required this.width,
    required this.height,
  });

  Rect.fromMap(Map map)
    : left = map['left'] as double,
      top = map['top'] as double,
      width = map['width'] as double,
      height = map['height'] as double;

  Map<String, Object?> toMap() => {
    'left': left,
    'top': top,
    'width': width,
    'height': height,
  };
}

sealed class Command {
  const Command();

  factory Command.fromMap(Map map) => switch (map['type']) {
    'Raw' => RawCommand.fromMap(map),
    'SendObject' => SendObjectCommand.fromMap(map),
    'Invoke' => InvokeCommand.fromMap(map),
    'Relay' => RelayCommand.fromMap(map),
    'ApproveRegistration' => ApproveRegistrationCommand.fromMap(map),
    'DenyRegistration' => DenyRegistrationCommand.fromMap(map),
    'PeerGone' => PeerGoneCommand.fromMap(map),
    'Register' => RegisterCommand.fromMap(map),
    'RequestHostList' => RequestHostListCommand.fromMap(map),
    'UpdateHostInfo' => UpdateHostInfoCommand.fromMap(map),
    'Unregister' => UnregisterCommand.fromMap(map),
    'SetHostVisible' => SetHostVisibleCommand.fromMap(map),
    'ConnectToHost' => ConnectToHostCommand.fromMap(map),
    'ReportConnectionFailed' => ReportConnectionFailedCommand.fromMap(map),
    'DeclareTouch' => DeclareTouchCommand.fromMap(map),
    'TouchInput' => TouchInputCommand.fromMap(map),
    'SendTouch' => SendTouchCommand.fromMap(map),
    'SendAccel' => SendAccelCommand.fromMap(map),
    'SendGyro' => SendGyroCommand.fromMap(map),
    'SendOrientation' => SendOrientationCommand.fromMap(map),
    'SendDPad' => SendDPadCommand.fromMap(map),
    'SendButton' => SendButtonCommand.fromMap(map),
    'SendMenuEvent' => SendMenuEventCommand.fromMap(map),
    'SendKeyString' => SendKeyStringCommand.fromMap(map),
    'SendNavigation' => SendNavigationCommand.fromMap(map),
    'SetCapabilities' => SetCapabilitiesCommand.fromMap(map),
    'ConfigureSensor' => ConfigureSensorCommand.fromMap(map),
    'SetReliability' => SetReliabilityCommand.fromMap(map),
    'SetControlMode' => SetControlModeCommand.fromMap(map),
    'Vibrate' => VibrateCommand.fromMap(map),
    'Pause' => PauseCommand.fromMap(map),
    'Ping' => PingCommand.fromMap(map),
    'RequestControlScheme' => RequestControlSchemeCommand.fromMap(map),
    'SendControlScheme' => SendControlSchemeCommand.fromMap(map),
    'SendControlSchemeUpdate' => SendControlSchemeUpdateCommand.fromMap(map),
    'LoadScheme' => LoadSchemeCommand.fromMap(map),
    'AssignScheme' => AssignSchemeCommand.fromMap(map),
    'BeginScheme' => BeginSchemeCommand.fromMap(map),
    'AddImage' => AddImageCommand.fromMap(map),
    'AddButton' => AddButtonCommand.fromMap(map),
    'AddDPad' => AddDPadCommand.fromMap(map),
    'AddText' => AddTextCommand.fromMap(map),
    'SetRect' => SetRectCommand.fromMap(map),
    'SetHitRect' => SetHitRectCommand.fromMap(map),
    'SetObjectHidden' => SetObjectHiddenCommand.fromMap(map),
    'SetObjectPage' => SetObjectPageCommand.fromMap(map),
    'ShowPage' => ShowPageCommand.fromMap(map),
    'SetSamplingMode' => SetSamplingModeCommand.fromMap(map),
    'ClearHitRect' => ClearHitRectCommand.fromMap(map),
    'SetColor' => SetColorCommand.fromMap(map),
    'SetTextSize' => SetTextSizeCommand.fromMap(map),
    'SetDeadzone' => SetDeadzoneCommand.fromMap(map),
    'SetRadial' => SetRadialCommand.fromMap(map),
    'RemoveMenuOption' => RemoveMenuOptionCommand.fromMap(map),
    'SetObjectText' => SetObjectTextCommand.fromMap(map),
    'ReplaceArtwork' => ReplaceArtworkCommand.fromMap(map),
    'RemoveObject' => RemoveObjectCommand.fromMap(map),
    'AddMenuOption' => AddMenuOptionCommand.fromMap(map),
    'SendSchemeChanges' => SendSchemeChangesCommand.fromMap(map),
    'PeerReachable' => PeerReachableCommand.fromMap(map),
    'ControlSchemeParsed' => ControlSchemeParsedCommand.fromMap(map),
    'StoreCookie' => StoreCookieCommand.fromMap(map),
    'RequestCookie' => RequestCookieCommand.fromMap(map),
    'SendCookie' => SendCookieCommand.fromMap(map),
    'UpdateWallet' => UpdateWalletCommand.fromMap(map),
    'PromptTrialUpsell' => PromptTrialUpsellCommand.fromMap(map),
    'WaitForNewHost' => WaitForNewHostCommand.fromMap(map),
    final other => throw FormatException('No Command is called $other'),
  };

  Map<String, Object?> toMap();
}

final class RawCommand extends Command {
  final String target;
  final ChannelType channel;
  final Reliability reliability;
  final Uint8List payload;

  const RawCommand({
    required this.target,
    required this.channel,
    required this.reliability,
    required this.payload,
  });

  RawCommand.fromMap(Map map)
    : target = map['target'] as String,
      channel = ChannelType.fromValue(map['channel'] as int),
      reliability = Reliability.fromValue(map['reliability'] as int),
      payload = map['payload'] as Uint8List;

  @override
  Map<String, Object?> toMap() => {
    'type': 'Raw',
    'target': target,
    'channel': channel.value,
    'reliability': reliability.value,
    'payload': payload,
  };
}

final class SendObjectCommand extends Command {
  final String target;
  final BMObject object;
  final ChannelType? channel;
  final Reliability? reliability;

  const SendObjectCommand({
    required this.target,
    required this.object,
    this.channel,
    this.reliability,
  });

  SendObjectCommand.fromMap(Map map)
    : target = map['target'] as String,
      object = BMObject.fromMap(map['object'] as Map),
      channel = _optional(map['channel'], (value) => ChannelType.fromValue(value as int)),
      reliability = _optional(map['reliability'], (value) => Reliability.fromValue(value as int));

  @override
  Map<String, Object?> toMap() => {
    'type': 'SendObject',
    'target': target,
    'object': object.toMap(),
    'channel': channel?.value,
    'reliability': reliability?.value,
  };
}

final class InvokeCommand extends Command {
  final String target;
  final String method;
  final String? returnMethod;
  final List<Value> params;

  const InvokeCommand({
    required this.target,
    required this.method,
    this.returnMethod,
    required this.params,
  });

  InvokeCommand.fromMap(Map map)
    : target = map['target'] as String,
      method = map['method'] as String,
      returnMethod = map['return_method'] as String?,
      params = [for (final item in map['params'] as List) Value.fromMap(item as Map)];

  @override
  Map<String, Object?> toMap() => {
    'type': 'Invoke',
    'target': target,
    'method': method,
    'return_method': returnMethod,
    'params': params.map((item) => item.toMap()).toList(),
  };
}

final class RelayCommand extends Command {
  final String target;
  final BMRegistryInfo destination;
  final String method;
  final String? returnMethod;
  final List<Value> params;

  const RelayCommand({
    required this.target,
    required this.destination,
    required this.method,
    this.returnMethod,
    required this.params,
  });

  RelayCommand.fromMap(Map map)
    : target = map['target'] as String,
      destination = BMRegistryInfo.fromMap(map['destination'] as Map),
      method = map['method'] as String,
      returnMethod = map['return_method'] as String?,
      params = [for (final item in map['params'] as List) Value.fromMap(item as Map)];

  @override
  Map<String, Object?> toMap() => {
    'type': 'Relay',
    'target': target,
    'destination': destination.toMap(),
    'method': method,
    'return_method': returnMethod,
    'params': params.map((item) => item.toMap()).toList(),
  };
}

final class ApproveRegistrationCommand extends Command {
  final String deviceId;

  const ApproveRegistrationCommand({
    required this.deviceId,
  });

  ApproveRegistrationCommand.fromMap(Map map)
    : deviceId = map['device_id'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'ApproveRegistration',
    'device_id': deviceId,
  };
}

final class DenyRegistrationCommand extends Command {
  final String deviceId;

  const DenyRegistrationCommand({
    required this.deviceId,
  });

  DenyRegistrationCommand.fromMap(Map map)
    : deviceId = map['device_id'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'DenyRegistration',
    'device_id': deviceId,
  };
}

final class PeerGoneCommand extends Command {
  final String deviceId;

  const PeerGoneCommand({
    required this.deviceId,
  });

  PeerGoneCommand.fromMap(Map map)
    : deviceId = map['device_id'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'PeerGone',
    'device_id': deviceId,
  };
}

final class RegisterCommand extends Command {
  final String target;
  final BMRegistryInfo info;
  final String? domain;
  final String? returnMethod;

  const RegisterCommand({
    required this.target,
    required this.info,
    this.domain,
    this.returnMethod,
  });

  RegisterCommand.fromMap(Map map)
    : target = map['target'] as String,
      info = BMRegistryInfo.fromMap(map['info'] as Map),
      domain = map['domain'] as String?,
      returnMethod = map['return_method'] as String?;

  @override
  Map<String, Object?> toMap() => {
    'type': 'Register',
    'target': target,
    'info': info.toMap(),
    'domain': domain,
    'return_method': returnMethod,
  };
}

final class RequestHostListCommand extends Command {
  final String target;
  final String? returnMethod;

  const RequestHostListCommand({
    required this.target,
    this.returnMethod,
  });

  RequestHostListCommand.fromMap(Map map)
    : target = map['target'] as String,
      returnMethod = map['return_method'] as String?;

  @override
  Map<String, Object?> toMap() => {
    'type': 'RequestHostList',
    'target': target,
    'return_method': returnMethod,
  };
}

final class UpdateHostInfoCommand extends Command {
  final String target;
  final BMRegistryInfo info;
  final String? returnMethod;

  const UpdateHostInfoCommand({
    required this.target,
    required this.info,
    this.returnMethod,
  });

  UpdateHostInfoCommand.fromMap(Map map)
    : target = map['target'] as String,
      info = BMRegistryInfo.fromMap(map['info'] as Map),
      returnMethod = map['return_method'] as String?;

  @override
  Map<String, Object?> toMap() => {
    'type': 'UpdateHostInfo',
    'target': target,
    'info': info.toMap(),
    'return_method': returnMethod,
  };
}

final class UnregisterCommand extends Command {
  final String target;
  final String? returnMethod;

  const UnregisterCommand({
    required this.target,
    this.returnMethod,
  });

  UnregisterCommand.fromMap(Map map)
    : target = map['target'] as String,
      returnMethod = map['return_method'] as String?;

  @override
  Map<String, Object?> toMap() => {
    'type': 'Unregister',
    'target': target,
    'return_method': returnMethod,
  };
}

final class SetHostVisibleCommand extends Command {
  final String target;
  final bool visible;
  final bool notifyEveryone;

  const SetHostVisibleCommand({
    required this.target,
    required this.visible,
    required this.notifyEveryone,
  });

  SetHostVisibleCommand.fromMap(Map map)
    : target = map['target'] as String,
      visible = map['visible'] as bool,
      notifyEveryone = map['notify_everyone'] as bool;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SetHostVisible',
    'target': target,
    'visible': visible,
    'notify_everyone': notifyEveryone,
  };
}

final class ConnectToHostCommand extends Command {
  final String target;
  final String hostId;

  const ConnectToHostCommand({
    required this.target,
    required this.hostId,
  });

  ConnectToHostCommand.fromMap(Map map)
    : target = map['target'] as String,
      hostId = map['host_id'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'ConnectToHost',
    'target': target,
    'host_id': hostId,
  };
}

final class ReportConnectionFailedCommand extends Command {
  final String target;
  final String controllerId;

  const ReportConnectionFailedCommand({
    required this.target,
    required this.controllerId,
  });

  ReportConnectionFailedCommand.fromMap(Map map)
    : target = map['target'] as String,
      controllerId = map['controller_id'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'ReportConnectionFailed',
    'target': target,
    'controller_id': controllerId,
  };
}

final class DeclareTouchCommand extends Command {
  final bool enabled;

  const DeclareTouchCommand({
    required this.enabled,
  });

  DeclareTouchCommand.fromMap(Map map)
    : enabled = map['enabled'] as bool;

  @override
  Map<String, Object?> toMap() => {
    'type': 'DeclareTouch',
    'enabled': enabled,
  };
}

final class TouchInputCommand extends Command {
  final String target;
  final List<TouchInput> inputs;

  const TouchInputCommand({
    required this.target,
    required this.inputs,
  });

  TouchInputCommand.fromMap(Map map)
    : target = map['target'] as String,
      inputs = [for (final item in map['inputs'] as List) TouchInput.fromMap(item as Map)];

  @override
  Map<String, Object?> toMap() => {
    'type': 'TouchInput',
    'target': target,
    'inputs': inputs.map((item) => item.toMap()).toList(),
  };
}

final class SendTouchCommand extends Command {
  final String target;
  final List<Touch> touches;

  const SendTouchCommand({
    required this.target,
    required this.touches,
  });

  SendTouchCommand.fromMap(Map map)
    : target = map['target'] as String,
      touches = [for (final item in map['touches'] as List) Touch.fromMap(item as Map)];

  @override
  Map<String, Object?> toMap() => {
    'type': 'SendTouch',
    'target': target,
    'touches': touches.map((item) => item.toMap()).toList(),
  };
}

final class SendAccelCommand extends Command {
  final String target;
  final double x;
  final double y;
  final double z;

  const SendAccelCommand({
    required this.target,
    required this.x,
    required this.y,
    required this.z,
  });

  SendAccelCommand.fromMap(Map map)
    : target = map['target'] as String,
      x = map['x'] as double,
      y = map['y'] as double,
      z = map['z'] as double;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SendAccel',
    'target': target,
    'x': x,
    'y': y,
    'z': z,
  };
}

final class SendGyroCommand extends Command {
  final String target;
  final double x;
  final double y;
  final double z;

  const SendGyroCommand({
    required this.target,
    required this.x,
    required this.y,
    required this.z,
  });

  SendGyroCommand.fromMap(Map map)
    : target = map['target'] as String,
      x = map['x'] as double,
      y = map['y'] as double,
      z = map['z'] as double;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SendGyro',
    'target': target,
    'x': x,
    'y': y,
    'z': z,
  };
}

final class SendOrientationCommand extends Command {
  final String target;
  final double x;
  final double y;
  final double z;
  final double w;

  const SendOrientationCommand({
    required this.target,
    required this.x,
    required this.y,
    required this.z,
    required this.w,
  });

  SendOrientationCommand.fromMap(Map map)
    : target = map['target'] as String,
      x = map['x'] as double,
      y = map['y'] as double,
      z = map['z'] as double,
      w = map['w'] as double;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SendOrientation',
    'target': target,
    'x': x,
    'y': y,
    'z': z,
    'w': w,
  };
}

final class SendDPadCommand extends Command {
  final String target;
  final int x;
  final int y;

  const SendDPadCommand({
    required this.target,
    required this.x,
    required this.y,
  });

  SendDPadCommand.fromMap(Map map)
    : target = map['target'] as String,
      x = map['x'] as int,
      y = map['y'] as int;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SendDPad',
    'target': target,
    'x': x,
    'y': y,
  };
}

final class SendButtonCommand extends Command {
  final String target;
  final String handler;
  final bool pressed;

  const SendButtonCommand({
    required this.target,
    required this.handler,
    required this.pressed,
  });

  SendButtonCommand.fromMap(Map map)
    : target = map['target'] as String,
      handler = map['handler'] as String,
      pressed = map['pressed'] as bool;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SendButton',
    'target': target,
    'handler': handler,
    'pressed': pressed,
  };
}

final class SendMenuEventCommand extends Command {
  final String target;
  final String event;

  const SendMenuEventCommand({
    required this.target,
    required this.event,
  });

  SendMenuEventCommand.fromMap(Map map)
    : target = map['target'] as String,
      event = map['event'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SendMenuEvent',
    'target': target,
    'event': event,
  };
}

final class SendKeyStringCommand extends Command {
  final String target;
  final String key;

  const SendKeyStringCommand({
    required this.target,
    required this.key,
  });

  SendKeyStringCommand.fromMap(Map map)
    : target = map['target'] as String,
      key = map['key'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SendKeyString',
    'target': target,
    'key': key,
  };
}

final class SendNavigationCommand extends Command {
  final String target;
  final String nav;

  const SendNavigationCommand({
    required this.target,
    required this.nav,
  });

  SendNavigationCommand.fromMap(Map map)
    : target = map['target'] as String,
      nav = map['nav'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SendNavigation',
    'target': target,
    'nav': nav,
  };
}

final class SetCapabilitiesCommand extends Command {
  final String target;
  final bool gyroscope;
  final bool orientation;

  const SetCapabilitiesCommand({
    required this.target,
    required this.gyroscope,
    required this.orientation,
  });

  SetCapabilitiesCommand.fromMap(Map map)
    : target = map['target'] as String,
      gyroscope = map['gyroscope'] as bool,
      orientation = map['orientation'] as bool;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SetCapabilities',
    'target': target,
    'gyroscope': gyroscope,
    'orientation': orientation,
  };
}

final class ConfigureSensorCommand extends Command {
  final String target;
  final Sensor sensor;
  final bool? enabled;
  final int? intervalMs;

  const ConfigureSensorCommand({
    required this.target,
    required this.sensor,
    this.enabled,
    this.intervalMs,
  });

  ConfigureSensorCommand.fromMap(Map map)
    : target = map['target'] as String,
      sensor = Sensor.fromValue(map['sensor'] as int),
      enabled = map['enabled'] as bool?,
      intervalMs = map['interval_ms'] as int?;

  @override
  Map<String, Object?> toMap() => {
    'type': 'ConfigureSensor',
    'target': target,
    'sensor': sensor.value,
    'enabled': enabled,
    'interval_ms': intervalMs,
  };
}

final class SetReliabilityCommand extends Command {
  final String target;
  final Reliability touch;
  final Reliability sensors;

  const SetReliabilityCommand({
    required this.target,
    required this.touch,
    required this.sensors,
  });

  SetReliabilityCommand.fromMap(Map map)
    : target = map['target'] as String,
      touch = Reliability.fromValue(map['touch'] as int),
      sensors = Reliability.fromValue(map['sensors'] as int);

  @override
  Map<String, Object?> toMap() => {
    'type': 'SetReliability',
    'target': target,
    'touch': touch.value,
    'sensors': sensors.value,
  };
}

final class SetControlModeCommand extends Command {
  final String target;
  final ControlMode mode;
  final String? text;

  const SetControlModeCommand({
    required this.target,
    required this.mode,
    this.text,
  });

  SetControlModeCommand.fromMap(Map map)
    : target = map['target'] as String,
      mode = ControlMode.fromValue(map['mode'] as int),
      text = map['text'] as String?;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SetControlMode',
    'target': target,
    'mode': mode.value,
    'text': text,
  };
}

final class VibrateCommand extends Command {
  final String target;

  const VibrateCommand({
    required this.target,
  });

  VibrateCommand.fromMap(Map map)
    : target = map['target'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'Vibrate',
    'target': target,
  };
}

final class PauseCommand extends Command {
  final String target;

  const PauseCommand({
    required this.target,
  });

  PauseCommand.fromMap(Map map)
    : target = map['target'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'Pause',
    'target': target,
  };
}

final class PingCommand extends Command {
  final String target;

  const PingCommand({
    required this.target,
  });

  PingCommand.fromMap(Map map)
    : target = map['target'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'Ping',
    'target': target,
  };
}

final class RequestControlSchemeCommand extends Command {
  final String target;
  final int width;
  final int height;

  const RequestControlSchemeCommand({
    required this.target,
    required this.width,
    required this.height,
  });

  RequestControlSchemeCommand.fromMap(Map map)
    : target = map['target'] as String,
      width = map['width'] as int,
      height = map['height'] as int;

  @override
  Map<String, Object?> toMap() => {
    'type': 'RequestControlScheme',
    'target': target,
    'width': width,
    'height': height,
  };
}

final class SendControlSchemeCommand extends Command {
  final String target;
  final Uint8List xml;

  const SendControlSchemeCommand({
    required this.target,
    required this.xml,
  });

  SendControlSchemeCommand.fromMap(Map map)
    : target = map['target'] as String,
      xml = map['xml'] as Uint8List;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SendControlScheme',
    'target': target,
    'xml': xml,
  };
}

final class SendControlSchemeUpdateCommand extends Command {
  final String target;
  final Uint8List xml;

  const SendControlSchemeUpdateCommand({
    required this.target,
    required this.xml,
  });

  SendControlSchemeUpdateCommand.fromMap(Map map)
    : target = map['target'] as String,
      xml = map['xml'] as Uint8List;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SendControlSchemeUpdate',
    'target': target,
    'xml': xml,
  };
}

final class LoadSchemeCommand extends Command {
  final int index;
  final Uint8List xml;
  final Screen? forScreen;

  const LoadSchemeCommand({
    required this.index,
    required this.xml,
    this.forScreen,
  });

  LoadSchemeCommand.fromMap(Map map)
    : index = map['index'] as int,
      xml = map['xml'] as Uint8List,
      forScreen = _optional(map['for_screen'], (value) => Screen.fromMap(value as Map));

  @override
  Map<String, Object?> toMap() => {
    'type': 'LoadScheme',
    'index': index,
    'xml': xml,
    'for_screen': forScreen?.toMap(),
  };
}

final class AssignSchemeCommand extends Command {
  final String device;
  final int index;

  const AssignSchemeCommand({
    required this.device,
    required this.index,
  });

  AssignSchemeCommand.fromMap(Map map)
    : device = map['device'] as String,
      index = map['index'] as int;

  @override
  Map<String, Object?> toMap() => {
    'type': 'AssignScheme',
    'device': device,
    'index': index,
  };
}

final class BeginSchemeCommand extends Command {
  final int index;
  final int width;
  final int height;
  final String orientation;
  final bool touchEnabled;
  final bool accelerometerEnabled;
  final String sample;
  final Screen? forScreen;

  const BeginSchemeCommand({
    required this.index,
    required this.width,
    required this.height,
    required this.orientation,
    required this.touchEnabled,
    required this.accelerometerEnabled,
    required this.sample,
    this.forScreen,
  });

  BeginSchemeCommand.fromMap(Map map)
    : index = map['index'] as int,
      width = map['width'] as int,
      height = map['height'] as int,
      orientation = map['orientation'] as String,
      touchEnabled = map['touch_enabled'] as bool,
      accelerometerEnabled = map['accelerometer_enabled'] as bool,
      sample = map['sample'] as String,
      forScreen = _optional(map['for_screen'], (value) => Screen.fromMap(value as Map));

  @override
  Map<String, Object?> toMap() => {
    'type': 'BeginScheme',
    'index': index,
    'width': width,
    'height': height,
    'orientation': orientation,
    'touch_enabled': touchEnabled,
    'accelerometer_enabled': accelerometerEnabled,
    'sample': sample,
    'for_screen': forScreen?.toMap(),
  };
}

final class AddImageCommand extends Command {
  final int index;
  final String name;
  final Rect rect;
  final Uint8List artwork;

  const AddImageCommand({
    required this.index,
    required this.name,
    required this.rect,
    required this.artwork,
  });

  AddImageCommand.fromMap(Map map)
    : index = map['index'] as int,
      name = map['name'] as String,
      rect = Rect.fromMap(map['rect'] as Map),
      artwork = map['artwork'] as Uint8List;

  @override
  Map<String, Object?> toMap() => {
    'type': 'AddImage',
    'index': index,
    'name': name,
    'rect': rect.toMap(),
    'artwork': artwork,
  };
}

final class AddButtonCommand extends Command {
  final int index;
  final String name;
  final String handler;
  final Rect rect;
  final Uint8List up;
  final Uint8List down;

  const AddButtonCommand({
    required this.index,
    required this.name,
    required this.handler,
    required this.rect,
    required this.up,
    required this.down,
  });

  AddButtonCommand.fromMap(Map map)
    : index = map['index'] as int,
      name = map['name'] as String,
      handler = map['handler'] as String,
      rect = Rect.fromMap(map['rect'] as Map),
      up = map['up'] as Uint8List,
      down = map['down'] as Uint8List;

  @override
  Map<String, Object?> toMap() => {
    'type': 'AddButton',
    'index': index,
    'name': name,
    'handler': handler,
    'rect': rect.toMap(),
    'up': up,
    'down': down,
  };
}

final class AddDPadCommand extends Command {
  final int index;
  final String name;
  final String handler;
  final Rect rect;
  final List<Uint8List> states;
  final double deadzone;
  final bool radial;

  const AddDPadCommand({
    required this.index,
    required this.name,
    required this.handler,
    required this.rect,
    required this.states,
    required this.deadzone,
    required this.radial,
  });

  AddDPadCommand.fromMap(Map map)
    : index = map['index'] as int,
      name = map['name'] as String,
      handler = map['handler'] as String,
      rect = Rect.fromMap(map['rect'] as Map),
      states = [for (final item in map['states'] as List) item as Uint8List],
      deadzone = map['deadzone'] as double,
      radial = map['radial'] as bool;

  @override
  Map<String, Object?> toMap() => {
    'type': 'AddDPad',
    'index': index,
    'name': name,
    'handler': handler,
    'rect': rect.toMap(),
    'states': states,
    'deadzone': deadzone,
    'radial': radial,
  };
}

final class AddTextCommand extends Command {
  final int index;
  final String name;
  final Rect rect;
  final String text;
  final double size;
  final int color;

  const AddTextCommand({
    required this.index,
    required this.name,
    required this.rect,
    required this.text,
    required this.size,
    required this.color,
  });

  AddTextCommand.fromMap(Map map)
    : index = map['index'] as int,
      name = map['name'] as String,
      rect = Rect.fromMap(map['rect'] as Map),
      text = map['text'] as String,
      size = map['size'] as double,
      color = map['color'] as int;

  @override
  Map<String, Object?> toMap() => {
    'type': 'AddText',
    'index': index,
    'name': name,
    'rect': rect.toMap(),
    'text': text,
    'size': size,
    'color': color,
  };
}

final class SetRectCommand extends Command {
  final int index;
  final String name;
  final Rect rect;

  const SetRectCommand({
    required this.index,
    required this.name,
    required this.rect,
  });

  SetRectCommand.fromMap(Map map)
    : index = map['index'] as int,
      name = map['name'] as String,
      rect = Rect.fromMap(map['rect'] as Map);

  @override
  Map<String, Object?> toMap() => {
    'type': 'SetRect',
    'index': index,
    'name': name,
    'rect': rect.toMap(),
  };
}

final class SetHitRectCommand extends Command {
  final int index;
  final String name;
  final Rect rect;

  const SetHitRectCommand({
    required this.index,
    required this.name,
    required this.rect,
  });

  SetHitRectCommand.fromMap(Map map)
    : index = map['index'] as int,
      name = map['name'] as String,
      rect = Rect.fromMap(map['rect'] as Map);

  @override
  Map<String, Object?> toMap() => {
    'type': 'SetHitRect',
    'index': index,
    'name': name,
    'rect': rect.toMap(),
  };
}

final class SetObjectHiddenCommand extends Command {
  final int index;
  final String name;
  final bool hidden;

  const SetObjectHiddenCommand({
    required this.index,
    required this.name,
    required this.hidden,
  });

  SetObjectHiddenCommand.fromMap(Map map)
    : index = map['index'] as int,
      name = map['name'] as String,
      hidden = map['hidden'] as bool;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SetObjectHidden',
    'index': index,
    'name': name,
    'hidden': hidden,
  };
}

final class SetObjectPageCommand extends Command {
  final int index;
  final String name;
  final int page;

  const SetObjectPageCommand({
    required this.index,
    required this.name,
    required this.page,
  });

  SetObjectPageCommand.fromMap(Map map)
    : index = map['index'] as int,
      name = map['name'] as String,
      page = map['page'] as int;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SetObjectPage',
    'index': index,
    'name': name,
    'page': page,
  };
}

final class ShowPageCommand extends Command {
  final int index;
  final int page;

  const ShowPageCommand({
    required this.index,
    required this.page,
  });

  ShowPageCommand.fromMap(Map map)
    : index = map['index'] as int,
      page = map['page'] as int;

  @override
  Map<String, Object?> toMap() => {
    'type': 'ShowPage',
    'index': index,
    'page': page,
  };
}

final class SetSamplingModeCommand extends Command {
  final int index;
  final String name;
  final String mode;

  const SetSamplingModeCommand({
    required this.index,
    required this.name,
    required this.mode,
  });

  SetSamplingModeCommand.fromMap(Map map)
    : index = map['index'] as int,
      name = map['name'] as String,
      mode = map['mode'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SetSamplingMode',
    'index': index,
    'name': name,
    'mode': mode,
  };
}

final class ClearHitRectCommand extends Command {
  final int index;
  final String name;

  const ClearHitRectCommand({
    required this.index,
    required this.name,
  });

  ClearHitRectCommand.fromMap(Map map)
    : index = map['index'] as int,
      name = map['name'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'ClearHitRect',
    'index': index,
    'name': name,
  };
}

final class SetColorCommand extends Command {
  final int index;
  final String name;
  final int color;

  const SetColorCommand({
    required this.index,
    required this.name,
    required this.color,
  });

  SetColorCommand.fromMap(Map map)
    : index = map['index'] as int,
      name = map['name'] as String,
      color = map['color'] as int;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SetColor',
    'index': index,
    'name': name,
    'color': color,
  };
}

final class SetTextSizeCommand extends Command {
  final int index;
  final String name;
  final double size;

  const SetTextSizeCommand({
    required this.index,
    required this.name,
    required this.size,
  });

  SetTextSizeCommand.fromMap(Map map)
    : index = map['index'] as int,
      name = map['name'] as String,
      size = map['size'] as double;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SetTextSize',
    'index': index,
    'name': name,
    'size': size,
  };
}

final class SetDeadzoneCommand extends Command {
  final int index;
  final String name;
  final double deadzone;

  const SetDeadzoneCommand({
    required this.index,
    required this.name,
    required this.deadzone,
  });

  SetDeadzoneCommand.fromMap(Map map)
    : index = map['index'] as int,
      name = map['name'] as String,
      deadzone = map['deadzone'] as double;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SetDeadzone',
    'index': index,
    'name': name,
    'deadzone': deadzone,
  };
}

final class SetRadialCommand extends Command {
  final int index;
  final String name;
  final bool radial;

  const SetRadialCommand({
    required this.index,
    required this.name,
    required this.radial,
  });

  SetRadialCommand.fromMap(Map map)
    : index = map['index'] as int,
      name = map['name'] as String,
      radial = map['radial'] as bool;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SetRadial',
    'index': index,
    'name': name,
    'radial': radial,
  };
}

final class RemoveMenuOptionCommand extends Command {
  final int index;
  final String title;

  const RemoveMenuOptionCommand({
    required this.index,
    required this.title,
  });

  RemoveMenuOptionCommand.fromMap(Map map)
    : index = map['index'] as int,
      title = map['title'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'RemoveMenuOption',
    'index': index,
    'title': title,
  };
}

final class SetObjectTextCommand extends Command {
  final int index;
  final String name;
  final String text;

  const SetObjectTextCommand({
    required this.index,
    required this.name,
    required this.text,
  });

  SetObjectTextCommand.fromMap(Map map)
    : index = map['index'] as int,
      name = map['name'] as String,
      text = map['text'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SetObjectText',
    'index': index,
    'name': name,
    'text': text,
  };
}

final class ReplaceArtworkCommand extends Command {
  final int index;
  final String name;
  final String asset;
  final Uint8List artwork;

  const ReplaceArtworkCommand({
    required this.index,
    required this.name,
    required this.asset,
    required this.artwork,
  });

  ReplaceArtworkCommand.fromMap(Map map)
    : index = map['index'] as int,
      name = map['name'] as String,
      asset = map['asset'] as String,
      artwork = map['artwork'] as Uint8List;

  @override
  Map<String, Object?> toMap() => {
    'type': 'ReplaceArtwork',
    'index': index,
    'name': name,
    'asset': asset,
    'artwork': artwork,
  };
}

final class RemoveObjectCommand extends Command {
  final int index;
  final String name;

  const RemoveObjectCommand({
    required this.index,
    required this.name,
  });

  RemoveObjectCommand.fromMap(Map map)
    : index = map['index'] as int,
      name = map['name'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'RemoveObject',
    'index': index,
    'name': name,
  };
}

final class AddMenuOptionCommand extends Command {
  final int index;
  final String title;
  final String event;
  final bool closeOnSelect;
  final int icon;

  const AddMenuOptionCommand({
    required this.index,
    required this.title,
    required this.event,
    required this.closeOnSelect,
    required this.icon,
  });

  AddMenuOptionCommand.fromMap(Map map)
    : index = map['index'] as int,
      title = map['title'] as String,
      event = map['event'] as String,
      closeOnSelect = map['close_on_select'] as bool,
      icon = map['icon'] as int;

  @override
  Map<String, Object?> toMap() => {
    'type': 'AddMenuOption',
    'index': index,
    'title': title,
    'event': event,
    'close_on_select': closeOnSelect,
    'icon': icon,
  };
}

final class SendSchemeChangesCommand extends Command {
  final String target;
  final int? index;

  const SendSchemeChangesCommand({
    required this.target,
    this.index,
  });

  SendSchemeChangesCommand.fromMap(Map map)
    : target = map['target'] as String,
      index = map['index'] as int?;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SendSchemeChanges',
    'target': target,
    'index': index,
  };
}

final class PeerReachableCommand extends Command {
  final DeviceCore device;

  const PeerReachableCommand({
    required this.device,
  });

  PeerReachableCommand.fromMap(Map map)
    : device = DeviceCore.fromMap(map['device'] as Map);

  @override
  Map<String, Object?> toMap() => {
    'type': 'PeerReachable',
    'device': device.toMap(),
  };
}

final class ControlSchemeParsedCommand extends Command {
  final String target;

  const ControlSchemeParsedCommand({
    required this.target,
  });

  ControlSchemeParsedCommand.fromMap(Map map)
    : target = map['target'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'ControlSchemeParsed',
    'target': target,
  };
}

final class StoreCookieCommand extends Command {
  final String target;
  final String name;
  final String value;

  const StoreCookieCommand({
    required this.target,
    required this.name,
    required this.value,
  });

  StoreCookieCommand.fromMap(Map map)
    : target = map['target'] as String,
      name = map['name'] as String,
      value = map['value'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'StoreCookie',
    'target': target,
    'name': name,
    'value': value,
  };
}

final class RequestCookieCommand extends Command {
  final String target;
  final String name;

  const RequestCookieCommand({
    required this.target,
    required this.name,
  });

  RequestCookieCommand.fromMap(Map map)
    : target = map['target'] as String,
      name = map['name'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'RequestCookie',
    'target': target,
    'name': name,
  };
}

final class SendCookieCommand extends Command {
  final String target;
  final String name;
  final String value;

  const SendCookieCommand({
    required this.target,
    required this.name,
    required this.value,
  });

  SendCookieCommand.fromMap(Map map)
    : target = map['target'] as String,
      name = map['name'] as String,
      value = map['value'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'SendCookie',
    'target': target,
    'name': name,
    'value': value,
  };
}

final class UpdateWalletCommand extends Command {
  final String target;

  const UpdateWalletCommand({
    required this.target,
  });

  UpdateWalletCommand.fromMap(Map map)
    : target = map['target'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'UpdateWallet',
    'target': target,
  };
}

final class PromptTrialUpsellCommand extends Command {
  final String target;

  const PromptTrialUpsellCommand({
    required this.target,
  });

  PromptTrialUpsellCommand.fromMap(Map map)
    : target = map['target'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'PromptTrialUpsell',
    'target': target,
  };
}

final class WaitForNewHostCommand extends Command {
  final String target;
  final String hostDeviceId;

  const WaitForNewHostCommand({
    required this.target,
    required this.hostDeviceId,
  });

  WaitForNewHostCommand.fromMap(Map map)
    : target = map['target'] as String,
      hostDeviceId = map['host_device_id'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'WaitForNewHost',
    'target': target,
    'host_device_id': hostDeviceId,
  };
}

final class BMVersion {
  final int major;
  final int minor;
  final int build;

  const BMVersion({
    required this.major,
    required this.minor,
    required this.build,
  });

  BMVersion.fromMap(Map map)
    : major = map['major'] as int,
      minor = map['minor'] as int,
      build = map['build'] as int;

  Map<String, Object?> toMap() => {
    'major': major,
    'minor': minor,
    'build': build,
  };
}

enum PacketType {
  data(0),
  ping(1),
  ack(2),
  echo(3),
  analysis(4),
  keepAlive(5);

  final int value;
  const PacketType(this.value);

  static PacketType fromValue(int value) => switch (value) {
    0 => data,
    1 => ping,
    2 => ack,
    3 => echo,
    4 => analysis,
    5 => keepAlive,
    _ => throw FormatException('No PacketType has the value $value'),
  };
}

/// Anything that can arrive on a connection. Not every frame is a BMPacket:
/// the version handshake is length prefixed like one but carries two version
/// fields instead of an object, and it is the first thing either side sends.
sealed class WireView {
  const WireView();

  factory WireView.fromMap(Map map) => switch (map['type']) {
    'Handshake' => HandshakeView.fromMap(map),
    'Packet' => PacketView.fromMap(map),
    final other => throw FormatException('No WireView is called $other'),
  };

  Map<String, Object?> toMap();
}

final class HandshakeView extends WireView {
  final BMVersion current;
  final BMVersion minimum;

  const HandshakeView({
    required this.current,
    required this.minimum,
  });

  HandshakeView.fromMap(Map map)
    : current = BMVersion.fromMap(map['current'] as Map),
      minimum = BMVersion.fromMap(map['minimum'] as Map);

  @override
  Map<String, Object?> toMap() => {
    'type': 'Handshake',
    'current': current.toMap(),
    'minimum': minimum.toMap(),
  };
}

/// A packet with its message left in decoded form.
final class PacketView extends WireView {
  final int sequence;
  final ChannelType channel;
  final double timestamp;
  final double rtt;
  final PacketType packetType;
  final DeviceType deviceType;
  final String deviceId;
  final String deviceName;
  final BMObject? message;

  const PacketView({
    this.sequence = 0,
    this.channel = ChannelType.broadcast,
    this.timestamp = 0.0,
    this.rtt = 0.0,
    this.packetType = PacketType.data,
    this.deviceType = DeviceType.any,
    this.deviceId = '',
    this.deviceName = '',
    this.message,
  });

  PacketView.fromMap(Map map)
    : sequence = map['sequence'] as int,
      channel = ChannelType.fromValue(map['channel'] as int),
      timestamp = map['timestamp'] as double,
      rtt = map['rtt'] as double,
      packetType = PacketType.fromValue(map['packet_type'] as int),
      deviceType = DeviceType.fromValue(map['device_type'] as int),
      deviceId = map['device_id'] as String,
      deviceName = map['device_name'] as String,
      message = _optional(map['message'], (value) => BMObject.fromMap(value as Map));

  @override
  Map<String, Object?> toMap() => {
    'type': 'Packet',
    'sequence': sequence,
    'channel': channel.value,
    'timestamp': timestamp,
    'rtt': rtt,
    'packet_type': packetType.value,
    'device_type': deviceType.value,
    'device_id': deviceId,
    'device_name': deviceName,
    'message': message?.toMap(),
  };
}

enum LinkRole {
  initiator(0),
  responder(1);

  final int value;
  const LinkRole(this.value);

  static LinkRole fromValue(int value) => switch (value) {
    0 => initiator,
    1 => responder,
    _ => throw FormatException('No LinkRole has the value $value'),
  };
}

enum LogLevel {
  error(1),
  warn(2),
  info(3),
  debug(4),
  trace(5);

  final int value;
  const LogLevel(this.value);

  static LogLevel fromValue(int value) => switch (value) {
    1 => error,
    2 => warn,
    3 => info,
    4 => debug,
    5 => trace,
    _ => throw FormatException('No LogLevel has the value $value'),
  };
}

final class DeviceRecord {
  final DeviceCore core;
  final BMRegistryInfo? info;

  const DeviceRecord({
    required this.core,
    this.info,
  });

  DeviceRecord.fromMap(Map map)
    : core = DeviceCore.fromMap(map['core'] as Map),
      info = _optional(map['info'], (value) => BMRegistryInfo.fromMap(value as Map));

  Map<String, Object?> toMap() => {
    'core': core.toMap(),
    'info': info?.toMap(),
  };
}

sealed class Event {
  const Event();

  factory Event.fromMap(Map map) => switch (map['type']) {
    'PeerSeen' => PeerSeenEvent.fromMap(map),
    'PeerConnected' => PeerConnectedEvent.fromMap(map),
    'PeerGone' => PeerGoneEvent.fromMap(map),
    'ConnectionFailed' => ConnectionFailedEvent.fromMap(map),
    'PeerRegistered' => PeerRegisteredEvent.fromMap(map),
    'RegistrationResult' => RegistrationResultEvent.fromMap(map),
    'HostInfoUpdateResult' => HostInfoUpdateResultEvent.fromMap(map),
    'UnregistrationResult' => UnregistrationResultEvent.fromMap(map),
    'RegistrationPending' => RegistrationPendingEvent.fromMap(map),
    'SlotAssigned' => SlotAssignedEvent.fromMap(map),
    'HostConnected' => HostConnectedEvent.fromMap(map),
    'HostUpdated' => HostUpdatedEvent.fromMap(map),
    'HostDisconnected' => HostDisconnectedEvent.fromMap(map),
    'HostList' => HostListEvent.fromMap(map),
    'DeviceConnectRequested' => DeviceConnectRequestedEvent.fromMap(map),
    'Relayed' => RelayedEvent.fromMap(map),
    'DeviceKilled' => DeviceKilledEvent.fromMap(map),
    'Touch' => TouchEvent.fromMap(map),
    'Accel' => AccelEvent.fromMap(map),
    'Gyro' => GyroEvent.fromMap(map),
    'Orientation' => OrientationEvent.fromMap(map),
    'DPad' => DPadEvent.fromMap(map),
    'Button' => ButtonEvent.fromMap(map),
    'Menu' => MenuEvent.fromMap(map),
    'KeyString' => KeyStringEvent.fromMap(map),
    'Navigation' => NavigationEvent.fromMap(map),
    'Capabilities' => CapabilitiesEvent.fromMap(map),
    'ControlConfig' => ControlConfigEvent.fromMap(map),
    'Vibrate' => VibrateEvent.fromMap(map),
    'Pause' => PauseEvent.fromMap(map),
    'ControlSchemeRequested' => ControlSchemeRequestedEvent.fromMap(map),
    'ControlSchemeParsed' => ControlSchemeParsedEvent.fromMap(map),
    'CookieRequested' => CookieRequestedEvent.fromMap(map),
    'CookieStored' => CookieStoredEvent.fromMap(map),
    'Cookie' => CookieEvent.fromMap(map),
    'Invoke' => InvokeEvent.fromMap(map),
    'ChunkProgress' => ChunkProgressEvent.fromMap(map),
    'ChunkComplete' => ChunkCompleteEvent.fromMap(map),
    final other => throw FormatException('No Event is called $other'),
  };

  Map<String, Object?> toMap();
}

final class PeerSeenEvent extends Event {
  final DeviceRecord record;

  const PeerSeenEvent({
    required this.record,
  });

  PeerSeenEvent.fromMap(Map map)
    : record = DeviceRecord.fromMap(map['record'] as Map);

  @override
  Map<String, Object?> toMap() => {
    'type': 'PeerSeen',
    'record': record.toMap(),
  };
}

final class PeerConnectedEvent extends Event {
  final DeviceRecord record;
  final int udpPort;

  const PeerConnectedEvent({
    required this.record,
    required this.udpPort,
  });

  PeerConnectedEvent.fromMap(Map map)
    : record = DeviceRecord.fromMap(map['record'] as Map),
      udpPort = map['udp_port'] as int;

  @override
  Map<String, Object?> toMap() => {
    'type': 'PeerConnected',
    'record': record.toMap(),
    'udp_port': udpPort,
  };
}

final class PeerGoneEvent extends Event {
  final String deviceId;

  const PeerGoneEvent({
    required this.deviceId,
  });

  PeerGoneEvent.fromMap(Map map)
    : deviceId = map['device_id'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'PeerGone',
    'device_id': deviceId,
  };
}

final class ConnectionFailedEvent extends Event {
  final String deviceId;

  const ConnectionFailedEvent({
    required this.deviceId,
  });

  ConnectionFailedEvent.fromMap(Map map)
    : deviceId = map['device_id'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'ConnectionFailed',
    'device_id': deviceId,
  };
}

final class PeerRegisteredEvent extends Event {
  final BMRegistryInfo info;
  final String? domain;
  final bool success;

  const PeerRegisteredEvent({
    required this.info,
    this.domain,
    required this.success,
  });

  PeerRegisteredEvent.fromMap(Map map)
    : info = BMRegistryInfo.fromMap(map['info'] as Map),
      domain = map['domain'] as String?,
      success = map['success'] as bool;

  @override
  Map<String, Object?> toMap() => {
    'type': 'PeerRegistered',
    'info': info.toMap(),
    'domain': domain,
    'success': success,
  };
}

final class RegistrationResultEvent extends Event {
  final bool success;

  const RegistrationResultEvent({
    required this.success,
  });

  RegistrationResultEvent.fromMap(Map map)
    : success = map['success'] as bool;

  @override
  Map<String, Object?> toMap() => {
    'type': 'RegistrationResult',
    'success': success,
  };
}

final class HostInfoUpdateResultEvent extends Event {
  final bool success;

  const HostInfoUpdateResultEvent({
    required this.success,
  });

  HostInfoUpdateResultEvent.fromMap(Map map)
    : success = map['success'] as bool;

  @override
  Map<String, Object?> toMap() => {
    'type': 'HostInfoUpdateResult',
    'success': success,
  };
}

final class UnregistrationResultEvent extends Event {
  final bool success;

  const UnregistrationResultEvent({
    required this.success,
  });

  UnregistrationResultEvent.fromMap(Map map)
    : success = map['success'] as bool;

  @override
  Map<String, Object?> toMap() => {
    'type': 'UnregistrationResult',
    'success': success,
  };
}

final class RegistrationPendingEvent extends Event {
  final BMRegistryInfo info;
  final String? domain;

  const RegistrationPendingEvent({
    required this.info,
    this.domain,
  });

  RegistrationPendingEvent.fromMap(Map map)
    : info = BMRegistryInfo.fromMap(map['info'] as Map),
      domain = map['domain'] as String?;

  @override
  Map<String, Object?> toMap() => {
    'type': 'RegistrationPending',
    'info': info.toMap(),
    'domain': domain,
  };
}

final class SlotAssignedEvent extends Event {
  final BMRegistryInfo info;

  const SlotAssignedEvent({
    required this.info,
  });

  SlotAssignedEvent.fromMap(Map map)
    : info = BMRegistryInfo.fromMap(map['info'] as Map);

  @override
  Map<String, Object?> toMap() => {
    'type': 'SlotAssigned',
    'info': info.toMap(),
  };
}

final class HostConnectedEvent extends Event {
  final BMRegistryInfo info;

  const HostConnectedEvent({
    required this.info,
  });

  HostConnectedEvent.fromMap(Map map)
    : info = BMRegistryInfo.fromMap(map['info'] as Map);

  @override
  Map<String, Object?> toMap() => {
    'type': 'HostConnected',
    'info': info.toMap(),
  };
}

final class HostUpdatedEvent extends Event {
  final BMRegistryInfo info;

  const HostUpdatedEvent({
    required this.info,
  });

  HostUpdatedEvent.fromMap(Map map)
    : info = BMRegistryInfo.fromMap(map['info'] as Map);

  @override
  Map<String, Object?> toMap() => {
    'type': 'HostUpdated',
    'info': info.toMap(),
  };
}

final class HostDisconnectedEvent extends Event {
  final BMRegistryInfo info;

  const HostDisconnectedEvent({
    required this.info,
  });

  HostDisconnectedEvent.fromMap(Map map)
    : info = BMRegistryInfo.fromMap(map['info'] as Map);

  @override
  Map<String, Object?> toMap() => {
    'type': 'HostDisconnected',
    'info': info.toMap(),
  };
}

final class HostListEvent extends Event {
  final List<BMRegistryInfo> infos;

  const HostListEvent({
    required this.infos,
  });

  HostListEvent.fromMap(Map map)
    : infos = [for (final item in map['infos'] as List) BMRegistryInfo.fromMap(item as Map)];

  @override
  Map<String, Object?> toMap() => {
    'type': 'HostList',
    'infos': infos.map((item) => item.toMap()).toList(),
  };
}

final class DeviceConnectRequestedEvent extends Event {
  final BMRegistryInfo info;

  const DeviceConnectRequestedEvent({
    required this.info,
  });

  DeviceConnectRequestedEvent.fromMap(Map map)
    : info = BMRegistryInfo.fromMap(map['info'] as Map);

  @override
  Map<String, Object?> toMap() => {
    'type': 'DeviceConnectRequested',
    'info': info.toMap(),
  };
}

final class RelayedEvent extends Event {
  final String? sender;
  final String destination;
  final String method;
  final String? returnMethod;
  final List<Value> params;

  const RelayedEvent({
    this.sender,
    required this.destination,
    required this.method,
    this.returnMethod,
    required this.params,
  });

  RelayedEvent.fromMap(Map map)
    : sender = map['sender'] as String?,
      destination = map['destination'] as String,
      method = map['method'] as String,
      returnMethod = map['return_method'] as String?,
      params = [for (final item in map['params'] as List) Value.fromMap(item as Map)];

  @override
  Map<String, Object?> toMap() => {
    'type': 'Relayed',
    'sender': sender,
    'destination': destination,
    'method': method,
    'return_method': returnMethod,
    'params': params.map((item) => item.toMap()).toList(),
  };
}

final class DeviceKilledEvent extends Event {
  final String deviceId;

  const DeviceKilledEvent({
    required this.deviceId,
  });

  DeviceKilledEvent.fromMap(Map map)
    : deviceId = map['device_id'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'DeviceKilled',
    'device_id': deviceId,
  };
}

final class TouchEvent extends Event {
  final String sender;
  final List<Touch> touches;

  const TouchEvent({
    required this.sender,
    required this.touches,
  });

  TouchEvent.fromMap(Map map)
    : sender = map['sender'] as String,
      touches = [for (final item in map['touches'] as List) Touch.fromMap(item as Map)];

  @override
  Map<String, Object?> toMap() => {
    'type': 'Touch',
    'sender': sender,
    'touches': touches.map((item) => item.toMap()).toList(),
  };
}

final class AccelEvent extends Event {
  final String sender;
  final double x;
  final double y;
  final double z;

  const AccelEvent({
    required this.sender,
    required this.x,
    required this.y,
    required this.z,
  });

  AccelEvent.fromMap(Map map)
    : sender = map['sender'] as String,
      x = map['x'] as double,
      y = map['y'] as double,
      z = map['z'] as double;

  @override
  Map<String, Object?> toMap() => {
    'type': 'Accel',
    'sender': sender,
    'x': x,
    'y': y,
    'z': z,
  };
}

final class GyroEvent extends Event {
  final String sender;
  final double x;
  final double y;
  final double z;

  const GyroEvent({
    required this.sender,
    required this.x,
    required this.y,
    required this.z,
  });

  GyroEvent.fromMap(Map map)
    : sender = map['sender'] as String,
      x = map['x'] as double,
      y = map['y'] as double,
      z = map['z'] as double;

  @override
  Map<String, Object?> toMap() => {
    'type': 'Gyro',
    'sender': sender,
    'x': x,
    'y': y,
    'z': z,
  };
}

final class OrientationEvent extends Event {
  final String sender;
  final double x;
  final double y;
  final double z;
  final double w;

  const OrientationEvent({
    required this.sender,
    required this.x,
    required this.y,
    required this.z,
    required this.w,
  });

  OrientationEvent.fromMap(Map map)
    : sender = map['sender'] as String,
      x = map['x'] as double,
      y = map['y'] as double,
      z = map['z'] as double,
      w = map['w'] as double;

  @override
  Map<String, Object?> toMap() => {
    'type': 'Orientation',
    'sender': sender,
    'x': x,
    'y': y,
    'z': z,
    'w': w,
  };
}

final class DPadEvent extends Event {
  final String sender;
  final int x;
  final int y;

  const DPadEvent({
    required this.sender,
    required this.x,
    required this.y,
  });

  DPadEvent.fromMap(Map map)
    : sender = map['sender'] as String,
      x = map['x'] as int,
      y = map['y'] as int;

  @override
  Map<String, Object?> toMap() => {
    'type': 'DPad',
    'sender': sender,
    'x': x,
    'y': y,
  };
}

final class ButtonEvent extends Event {
  final String sender;
  final String handler;
  final bool pressed;

  const ButtonEvent({
    required this.sender,
    required this.handler,
    required this.pressed,
  });

  ButtonEvent.fromMap(Map map)
    : sender = map['sender'] as String,
      handler = map['handler'] as String,
      pressed = map['pressed'] as bool;

  @override
  Map<String, Object?> toMap() => {
    'type': 'Button',
    'sender': sender,
    'handler': handler,
    'pressed': pressed,
  };
}

final class MenuEvent extends Event {
  final String sender;
  final String event;

  const MenuEvent({
    required this.sender,
    required this.event,
  });

  MenuEvent.fromMap(Map map)
    : sender = map['sender'] as String,
      event = map['event'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'Menu',
    'sender': sender,
    'event': event,
  };
}

final class KeyStringEvent extends Event {
  final String sender;
  final String key;

  const KeyStringEvent({
    required this.sender,
    required this.key,
  });

  KeyStringEvent.fromMap(Map map)
    : sender = map['sender'] as String,
      key = map['key'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'KeyString',
    'sender': sender,
    'key': key,
  };
}

final class NavigationEvent extends Event {
  final String sender;
  final String nav;

  const NavigationEvent({
    required this.sender,
    required this.nav,
  });

  NavigationEvent.fromMap(Map map)
    : sender = map['sender'] as String,
      nav = map['nav'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'Navigation',
    'sender': sender,
    'nav': nav,
  };
}

final class CapabilitiesEvent extends Event {
  final String sender;
  final bool gyroscope;
  final bool orientation;

  const CapabilitiesEvent({
    required this.sender,
    required this.gyroscope,
    required this.orientation,
  });

  CapabilitiesEvent.fromMap(Map map)
    : sender = map['sender'] as String,
      gyroscope = map['gyroscope'] as bool,
      orientation = map['orientation'] as bool;

  @override
  Map<String, Object?> toMap() => {
    'type': 'Capabilities',
    'sender': sender,
    'gyroscope': gyroscope,
    'orientation': orientation,
  };
}

final class ControlConfigEvent extends Event {
  final bool? touchEnabled;
  final bool? accelEnabled;
  final bool? gyroEnabled;
  final bool? orientationEnabled;
  final int? touchIntervalMs;
  final int? accelIntervalMs;
  final int? gyroIntervalMs;
  final int? orientationIntervalMs;
  final ControlMode? controlMode;
  final String? portalId;
  final String? returnAppId;
  final String? startString;

  const ControlConfigEvent({
    this.touchEnabled,
    this.accelEnabled,
    this.gyroEnabled,
    this.orientationEnabled,
    this.touchIntervalMs,
    this.accelIntervalMs,
    this.gyroIntervalMs,
    this.orientationIntervalMs,
    this.controlMode,
    this.portalId,
    this.returnAppId,
    this.startString,
  });

  ControlConfigEvent.fromMap(Map map)
    : touchEnabled = map['touch_enabled'] as bool?,
      accelEnabled = map['accel_enabled'] as bool?,
      gyroEnabled = map['gyro_enabled'] as bool?,
      orientationEnabled = map['orientation_enabled'] as bool?,
      touchIntervalMs = map['touch_interval_ms'] as int?,
      accelIntervalMs = map['accel_interval_ms'] as int?,
      gyroIntervalMs = map['gyro_interval_ms'] as int?,
      orientationIntervalMs = map['orientation_interval_ms'] as int?,
      controlMode = _optional(map['control_mode'], (value) => ControlMode.fromValue(value as int)),
      portalId = map['portal_id'] as String?,
      returnAppId = map['return_app_id'] as String?,
      startString = map['start_string'] as String?;

  @override
  Map<String, Object?> toMap() => {
    'type': 'ControlConfig',
    'touch_enabled': touchEnabled,
    'accel_enabled': accelEnabled,
    'gyro_enabled': gyroEnabled,
    'orientation_enabled': orientationEnabled,
    'touch_interval_ms': touchIntervalMs,
    'accel_interval_ms': accelIntervalMs,
    'gyro_interval_ms': gyroIntervalMs,
    'orientation_interval_ms': orientationIntervalMs,
    'control_mode': controlMode?.value,
    'portal_id': portalId,
    'return_app_id': returnAppId,
    'start_string': startString,
  };
}

final class VibrateEvent extends Event {
  final String sender;

  const VibrateEvent({
    required this.sender,
  });

  VibrateEvent.fromMap(Map map)
    : sender = map['sender'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'Vibrate',
    'sender': sender,
  };
}

final class PauseEvent extends Event {
  final String sender;

  const PauseEvent({
    required this.sender,
  });

  PauseEvent.fromMap(Map map)
    : sender = map['sender'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'Pause',
    'sender': sender,
  };
}

final class ControlSchemeRequestedEvent extends Event {
  final String sender;
  final int width;
  final int height;
  final String requester;
  final bool answered;
  final int? index;

  const ControlSchemeRequestedEvent({
    required this.sender,
    required this.width,
    required this.height,
    required this.requester,
    required this.answered,
    this.index,
  });

  ControlSchemeRequestedEvent.fromMap(Map map)
    : sender = map['sender'] as String,
      width = map['width'] as int,
      height = map['height'] as int,
      requester = map['requester'] as String,
      answered = map['answered'] as bool,
      index = map['index'] as int?;

  @override
  Map<String, Object?> toMap() => {
    'type': 'ControlSchemeRequested',
    'sender': sender,
    'width': width,
    'height': height,
    'requester': requester,
    'answered': answered,
    'index': index,
  };
}

final class ControlSchemeParsedEvent extends Event {
  final String sender;
  final String deviceId;

  const ControlSchemeParsedEvent({
    required this.sender,
    required this.deviceId,
  });

  ControlSchemeParsedEvent.fromMap(Map map)
    : sender = map['sender'] as String,
      deviceId = map['device_id'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'ControlSchemeParsed',
    'sender': sender,
    'device_id': deviceId,
  };
}

final class CookieRequestedEvent extends Event {
  final String sender;
  final String name;

  const CookieRequestedEvent({
    required this.sender,
    required this.name,
  });

  CookieRequestedEvent.fromMap(Map map)
    : sender = map['sender'] as String,
      name = map['name'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'CookieRequested',
    'sender': sender,
    'name': name,
  };
}

final class CookieStoredEvent extends Event {
  final String sender;
  final String name;
  final String value;

  const CookieStoredEvent({
    required this.sender,
    required this.name,
    required this.value,
  });

  CookieStoredEvent.fromMap(Map map)
    : sender = map['sender'] as String,
      name = map['name'] as String,
      value = map['value'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'CookieStored',
    'sender': sender,
    'name': name,
    'value': value,
  };
}

final class CookieEvent extends Event {
  final String sender;
  final String name;
  final String value;

  const CookieEvent({
    required this.sender,
    required this.name,
    required this.value,
  });

  CookieEvent.fromMap(Map map)
    : sender = map['sender'] as String,
      name = map['name'] as String,
      value = map['value'] as String;

  @override
  Map<String, Object?> toMap() => {
    'type': 'Cookie',
    'sender': sender,
    'name': name,
    'value': value,
  };
}

final class InvokeEvent extends Event {
  final String? sender;
  final String method;
  final String? returnMethod;
  final List<Value> params;

  const InvokeEvent({
    this.sender,
    required this.method,
    this.returnMethod,
    required this.params,
  });

  InvokeEvent.fromMap(Map map)
    : sender = map['sender'] as String?,
      method = map['method'] as String,
      returnMethod = map['return_method'] as String?,
      params = [for (final item in map['params'] as List) Value.fromMap(item as Map)];

  @override
  Map<String, Object?> toMap() => {
    'type': 'Invoke',
    'sender': sender,
    'method': method,
    'return_method': returnMethod,
    'params': params.map((item) => item.toMap()).toList(),
  };
}

final class ChunkProgressEvent extends Event {
  final String deviceId;
  final String setId;
  final int current;
  final int total;

  const ChunkProgressEvent({
    required this.deviceId,
    required this.setId,
    required this.current,
    required this.total,
  });

  ChunkProgressEvent.fromMap(Map map)
    : deviceId = map['device_id'] as String,
      setId = map['set_id'] as String,
      current = map['current'] as int,
      total = map['total'] as int;

  @override
  Map<String, Object?> toMap() => {
    'type': 'ChunkProgress',
    'device_id': deviceId,
    'set_id': setId,
    'current': current,
    'total': total,
  };
}

final class ChunkCompleteEvent extends Event {
  final String deviceId;
  final String setId;
  final Uint8List blob;

  const ChunkCompleteEvent({
    required this.deviceId,
    required this.setId,
    required this.blob,
  });

  ChunkCompleteEvent.fromMap(Map map)
    : deviceId = map['device_id'] as String,
      setId = map['set_id'] as String,
      blob = map['blob'] as Uint8List;

  @override
  Map<String, Object?> toMap() => {
    'type': 'ChunkComplete',
    'device_id': deviceId,
    'set_id': setId,
    'blob': blob,
  };
}

/// Which path an outgoing message is built for, and where that path leads.
sealed class Via {
  const Via();

  factory Via.fromMap(Map map) => switch (map['type']) {
    'Stream' => const StreamVia(),
    'Datagram' => DatagramVia.fromMap(map),
    final other => throw FormatException('No Via is called $other'),
  };

  Map<String, Object?> toMap();
}

final class StreamVia extends Via {
  const StreamVia();

  @override
  Map<String, Object?> toMap() => {
    'type': 'Stream',
  };
}

final class DatagramVia extends Via {
  final String address;
  final int port;

  const DatagramVia({
    required this.address,
    required this.port,
  });

  DatagramVia.fromMap(Map map)
    : address = map['address'] as String,
      port = map['port'] as int;

  @override
  Map<String, Object?> toMap() => {
    'type': 'Datagram',
    'address': address,
    'port': port,
  };
}

final class Outgoing {
  final String targetDeviceId;
  final ChannelType channel;
  final Reliability reliability;
  final Via via;
  final Uint8List payload;

  const Outgoing({
    required this.targetDeviceId,
    required this.channel,
    required this.reliability,
    required this.via,
    required this.payload,
  });

  Outgoing.fromMap(Map map)
    : targetDeviceId = map['target_device_id'] as String,
      channel = ChannelType.fromValue(map['channel'] as int),
      reliability = Reliability.fromValue(map['reliability'] as int),
      via = Via.fromMap(map['via'] as Map),
      payload = map['payload'] as Uint8List;

  Map<String, Object?> toMap() => {
    'target_device_id': targetDeviceId,
    'channel': channel.value,
    'reliability': reliability.value,
    'via': via.toMap(),
    'payload': payload,
  };
}

final class ProcessOutput {
  final List<Event> events;
  final List<Outgoing> outgoings;

  /// When the engine next wants to hear from the clock, across everything it
  /// has scheduled. For a timer.
  final int? nextTimeMs;

  /// The earliest moment a send of the kind just emitted would be accepted,
  /// when that send was weighed against a cadence. For skipping calls that
  /// have no chance.
  final int? nextSendMs;

  const ProcessOutput({
    required this.events,
    required this.outgoings,
    this.nextTimeMs,
    this.nextSendMs,
  });

  ProcessOutput.fromMap(Map map)
    : events = [for (final item in map['events'] as List) Event.fromMap(item as Map)],
      outgoings = [for (final item in map['outgoings'] as List) Outgoing.fromMap(item as Map)],
      nextTimeMs = map['next_time_ms'] as int?,
      nextSendMs = map['next_send_ms'] as int?;

  Map<String, Object?> toMap() => {
    'events': events.map((item) => item.toMap()).toList(),
    'outgoings': outgoings.map((item) => item.toMap()).toList(),
    'next_time_ms': nextTimeMs,
    'next_send_ms': nextSendMs,
  };
}

sealed class SchemeOffer {
  const SchemeOffer();

  factory SchemeOffer.fromMap(Map map) => switch (map['type']) {
    'Updated' => UpdatedOffer.fromMap(map),
    'Consumed' => const ConsumedOffer(),
    'NotScheme' => const NotSchemeOffer(),
    final other => throw FormatException('No SchemeOffer is called $other'),
  };

  Map<String, Object?> toMap();
}

final class UpdatedOffer extends SchemeOffer {
  final Uint8List scheme;
  final bool initial;

  const UpdatedOffer({
    required this.scheme,
    required this.initial,
  });

  UpdatedOffer.fromMap(Map map)
    : scheme = map['scheme'] as Uint8List,
      initial = map['initial'] as bool;

  @override
  Map<String, Object?> toMap() => {
    'type': 'Updated',
    'scheme': scheme,
    'initial': initial,
  };
}

final class ConsumedOffer extends SchemeOffer {
  const ConsumedOffer();

  @override
  Map<String, Object?> toMap() => {
    'type': 'Consumed',
  };
}

final class NotSchemeOffer extends SchemeOffer {
  const NotSchemeOffer();

  @override
  Map<String, Object?> toMap() => {
    'type': 'NotScheme',
  };
}

enum VersionCheck {
  compatible(0),
  localTooOld(1),
  remoteTooOld(2);

  final int value;
  const VersionCheck(this.value);

  static VersionCheck fromValue(int value) => switch (value) {
    0 => compatible,
    1 => localTooOld,
    2 => remoteTooOld,
    _ => throw FormatException('No VersionCheck has the value $value'),
  };
}

sealed class HandshakeOutcome {
  const HandshakeOutcome();

  factory HandshakeOutcome.fromMap(Map map) => switch (map['type']) {
    'Passthrough' => const PassthroughOutcome(),
    'Received' => ReceivedOutcome.fromMap(map),
    final other => throw FormatException('No HandshakeOutcome is called $other'),
  };

  Map<String, Object?> toMap();
}

final class PassthroughOutcome extends HandshakeOutcome {
  const PassthroughOutcome();

  @override
  Map<String, Object?> toMap() => {
    'type': 'Passthrough',
  };
}

final class ReceivedOutcome extends HandshakeOutcome {
  final BMVersion current;
  final BMVersion minimum;
  final VersionCheck check;
  final Uint8List? reply;

  const ReceivedOutcome({
    required this.current,
    required this.minimum,
    required this.check,
    this.reply,
  });

  ReceivedOutcome.fromMap(Map map)
    : current = BMVersion.fromMap(map['current'] as Map),
      minimum = BMVersion.fromMap(map['minimum'] as Map),
      check = VersionCheck.fromValue(map['check'] as int),
      reply = map['reply'] as Uint8List?;

  @override
  Map<String, Object?> toMap() => {
    'type': 'Received',
    'current': current.toMap(),
    'minimum': minimum.toMap(),
    'check': check.value,
    'reply': reply,
  };
}

/// What a policy sniffer made of the bytes it was given.
sealed class Sniff {
  const Sniff();

  factory Sniff.fromMap(Map map) => switch (map['type']) {
    'Wait' => const WaitSniff(),
    'Answer' => const AnswerSniff(),
    'Passthrough' => PassthroughSniff.fromMap(map),
    final other => throw FormatException('No Sniff is called $other'),
  };

  Map<String, Object?> toMap();
}

final class WaitSniff extends Sniff {
  const WaitSniff();

  @override
  Map<String, Object?> toMap() => {
    'type': 'Wait',
  };
}

final class AnswerSniff extends Sniff {
  const AnswerSniff();

  @override
  Map<String, Object?> toMap() => {
    'type': 'Answer',
  };
}

final class PassthroughSniff extends Sniff {
  final Uint8List data;

  const PassthroughSniff({
    required this.data,
  });

  PassthroughSniff.fromMap(Map map)
    : data = map['data'] as Uint8List;

  @override
  Map<String, Object?> toMap() => {
    'type': 'Passthrough',
    'data': data,
  };
}

final class LogRecord {
  final int seq;
  final LogLevel level;
  final String target;
  final String message;

  const LogRecord({
    required this.seq,
    required this.level,
    required this.target,
    required this.message,
  });

  LogRecord.fromMap(Map map)
    : seq = map['seq'] as int,
      level = LogLevel.fromValue(map['level'] as int),
      target = map['target'] as String,
      message = map['message'] as String;

  Map<String, Object?> toMap() => {
    'seq': seq,
    'level': level.value,
    'target': target,
    'message': message,
  };
}

final class LogDrain {
  final List<LogRecord> records;
  final int dropped;

  const LogDrain({
    required this.records,
    required this.dropped,
  });

  LogDrain.fromMap(Map map)
    : records = [for (final item in map['records'] as List) LogRecord.fromMap(item as Map)],
      dropped = map['dropped'] as int;

  Map<String, Object?> toMap() => {
    'records': records.map((item) => item.toMap()).toList(),
    'dropped': dropped,
  };
}

final class VersionInfo {
  final String library;
  final String sdk;
  final String sdkMinimum;

  const VersionInfo({
    required this.library,
    required this.sdk,
    required this.sdkMinimum,
  });

  VersionInfo.fromMap(Map map)
    : library = map['library'] as String,
      sdk = map['sdk'] as String,
      sdkMinimum = map['sdk_minimum'] as String;

  Map<String, Object?> toMap() => {
    'library': library,
    'sdk': sdk,
    'sdk_minimum': sdkMinimum,
  };
}

enum ErrorCode {
  invalidArgument(1),
  invalidPayload(2),
  deviceIdRequired(3),
  deviceTypeRequired(4),
  screenRequired(5),
  chunkSize(6),
  emptyTarget(7),
  unknownDevice(8),
  notRegistered(9),
  encode(10),
  badScheme(11),
  badMessage(12),
  messageTooLong(13),
  panicked(14);

  final int value;
  const ErrorCode(this.value);

  static ErrorCode fromValue(int value) => switch (value) {
    1 => invalidArgument,
    2 => invalidPayload,
    3 => deviceIdRequired,
    4 => deviceTypeRequired,
    5 => screenRequired,
    6 => chunkSize,
    7 => emptyTarget,
    8 => unknownDevice,
    9 => notRegistered,
    10 => encode,
    11 => badScheme,
    12 => badMessage,
    13 => messageTooLong,
    14 => panicked,
    _ => throw FormatException('No ErrorCode has the value $value'),
  };
}
