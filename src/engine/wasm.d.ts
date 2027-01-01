// SPDX-License-Identifier: MPL-2.0
// Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

// Generated from the Rust types. Do not edit by hand. Run: UPDATE_BINDINGS=1 cargo test bindings

export interface BMAddress {
    address: string;
    unreliablePort: number;
    reliablePort: number;
}

export interface DeviceCore {
    deviceId: string;
    deviceName: string;
    deviceType: DeviceType;
    address?: BMAddress | null | undefined;
}

export interface EngineConfig {
    /**
     * This can be used for games or controllers with a built-in server.
     * A server device must always serve, no matter what.
     */
    server?: boolean;
    /**
     * Whether the engine opens game sessions itself once a game acknowledges
     * the connection. Needs a screen, since it asks for a control scheme.
     */
    opensSessions?: boolean;
    gyroscope?: boolean;
    orientation?: boolean;
    screenWidth?: number;
    screenHeight?: number;
    /** Whether a registry lets devices in without being asked. */
    approvesRegistrations?: boolean;
    /**
     * Whether the caller has an unreliable path it can write to. Leaving this
     * false means every message comes back framed for a stream, which every
     * peer accepts. It says nothing about owning a socket: a transport that
     * relays to one elsewhere still has the path.
     */
    datagrams?: boolean;
    maxChunkBytes?: number;
}

/**
 * What a transport knows about bytes it just received.
 *
 * Every field is optional: a transport that carries no addressing of its own
 * has nothing to say and leaves them all out.
 */
export interface Arrival {
    source?: string | null | undefined;
    datagram?: boolean;
    nowMs?: number | null | undefined;
}

export interface StringValue {
    String: string;
}

export interface BoolValue {
    Bool: boolean;
}

export interface I16Value {
    I16: number;
}

export interface U16Value {
    U16: number;
}

export interface I32Value {
    I32: number;
}

export interface U32Value {
    U32: number;
}

export interface F32Value {
    F32: number;
}

export interface F64Value {
    F64: number;
}

export interface ObjectValue {
    Object: BMObject;
}

export type Value =
    | StringValue
    | BoolValue
    | I16Value
    | U16Value
    | I32Value
    | U32Value
    | F32Value
    | F64Value
    | ObjectValue;

export interface BMArray {
    items: Value[];
}

export interface BMRegistryInfo {
    slotId: number;
    appId: string;
    currentPlayers?: number | null | undefined;
    maxPlayers?: number | null | undefined;
    device: DeviceCore;
    deviceAddress: BMAddress;
}

export interface Acceleration {
    x: number;
    y: number;
    z: number;
}

export interface Touch {
    id: number;
    x: number;
    y: number;
    screenWidth: number;
    screenHeight: number;
    state: TouchState;
}

export interface TouchSet {
    touches: Touch[];
}

export interface AckPacket {
    device: DeviceCore;
    deviceAddress: BMAddress;
}

export interface Ping {
    deviceId: string;
    address: BMAddress;
}

export interface StringLiteral {
    value: string;
}

export interface BMByteChunk {
    setId: string;
    startByte: number;
    chunkSize: number;
    totalSize: number;
    data: Uint8Array;
}

export interface BMGyro {
    x: number;
    y: number;
    z: number;
}

export interface Orientation {
    x: number;
    y: number;
    z: number;
    w: number;
}

export interface DPadUpdate {
    x: number;
    y: number;
}

export interface BMInvoke {
    id: number;
    method: string;
    returnMethod?: string | null | undefined;
    params: Value[];
}

export interface BMArrayObject {
    BMArray: BMArray;
}

export interface BMAddressObject {
    BMAddress: BMAddress;
}

export interface BMRegistryInfoObject {
    BMRegistryInfo: BMRegistryInfo;
}

export interface AccelerationObject {
    Acceleration: Acceleration;
}

export interface TouchSetObject {
    TouchSet: TouchSet;
}

export interface AckPacketObject {
    AckPacket: AckPacket;
}

export interface PingObject {
    Ping: Ping;
}

export interface StringLiteralObject {
    StringLiteral: StringLiteral;
}

export interface ShakeObject {
    Shake: null | undefined;
}

export interface BMByteChunkObject {
    BMByteChunk: BMByteChunk;
}

export interface BMGyroObject {
    BMGyro: BMGyro;
}

export interface OrientationObject {
    Orientation: Orientation;
}

export interface DPadUpdateObject {
    DPadUpdate: DPadUpdate;
}

export interface BMInvokeObject {
    BMInvoke: BMInvoke;
}

export interface BMParameterObject {
    BMParameter: Value;
}

export type BMObject =
    | BMArrayObject
    | BMAddressObject
    | BMRegistryInfoObject
    | AccelerationObject
    | TouchSetObject
    | AckPacketObject
    | PingObject
    | StringLiteralObject
    | ShakeObject
    | BMByteChunkObject
    | BMGyroObject
    | OrientationObject
    | DPadUpdateObject
    | BMInvokeObject
    | BMParameterObject;

export interface PointerInput {
    type: 'Pointer';
    id: number;
    x: number;
    y: number;
    phase: TouchPhase;
    screenWidth: number;
    screenHeight: number;
}

export interface CancelAllInput {
    type: 'CancelAll';
}

export type TouchInput =
    | PointerInput
    | CancelAllInput;

export interface Screen {
    width: number;
    height: number;
}

/**
 * A rectangle in design pixels, which is what a game thinks in. Normalised to
 * the fractions the wire carries when the object is added.
 */
export interface Rect {
    left: number;
    top: number;
    width: number;
    height: number;
}

export interface RawCommand {
    type: 'Raw';
    target: string;
    channel: ChannelType;
    reliability: Reliability;
    payload: Uint8Array;
}

export interface SendObjectCommand {
    type: 'SendObject';
    target: string;
    object: BMObject;
    channel?: ChannelType | null | undefined;
    reliability?: Reliability | null | undefined;
}

export interface InvokeCommand {
    type: 'Invoke';
    target: string;
    method: string;
    returnMethod?: string | null | undefined;
    params: Value[];
}

export interface RelayCommand {
    type: 'Relay';
    target: string;
    destination: BMRegistryInfo;
    method: string;
    returnMethod?: string | null | undefined;
    params: Value[];
}

export interface ApproveRegistrationCommand {
    type: 'ApproveRegistration';
    deviceId: string;
}

export interface DenyRegistrationCommand {
    type: 'DenyRegistration';
    deviceId: string;
}

export interface PeerGoneCommand {
    type: 'PeerGone';
    deviceId: string;
}

export interface RegisterCommand {
    type: 'Register';
    target: string;
    info: BMRegistryInfo;
    domain?: string | null | undefined;
    returnMethod?: string | null | undefined;
}

export interface RequestHostListCommand {
    type: 'RequestHostList';
    target: string;
    returnMethod?: string | null | undefined;
}

export interface UpdateHostInfoCommand {
    type: 'UpdateHostInfo';
    target: string;
    info: BMRegistryInfo;
    returnMethod?: string | null | undefined;
}

export interface UnregisterCommand {
    type: 'Unregister';
    target: string;
    returnMethod?: string | null | undefined;
}

export interface SetHostVisibleCommand {
    type: 'SetHostVisible';
    target: string;
    visible: boolean;
    notifyEveryone: boolean;
}

export interface ConnectToHostCommand {
    type: 'ConnectToHost';
    target: string;
    hostId: string;
}

export interface ReportConnectionFailedCommand {
    type: 'ReportConnectionFailed';
    target: string;
    controllerId: string;
}

export interface DeclareTouchCommand {
    type: 'DeclareTouch';
    enabled: boolean;
}

export interface TouchInputCommand {
    type: 'TouchInput';
    target: string;
    inputs: TouchInput[];
}

export interface SendTouchCommand {
    type: 'SendTouch';
    target: string;
    touches: Touch[];
}

export interface SendAccelCommand {
    type: 'SendAccel';
    target: string;
    x: number;
    y: number;
    z: number;
}

export interface SendGyroCommand {
    type: 'SendGyro';
    target: string;
    x: number;
    y: number;
    z: number;
}

export interface SendOrientationCommand {
    type: 'SendOrientation';
    target: string;
    x: number;
    y: number;
    z: number;
    w: number;
}

export interface SendDPadCommand {
    type: 'SendDPad';
    target: string;
    x: number;
    y: number;
}

export interface SendButtonCommand {
    type: 'SendButton';
    target: string;
    handler: string;
    pressed: boolean;
}

export interface SendMenuEventCommand {
    type: 'SendMenuEvent';
    target: string;
    event: string;
}

export interface SendKeyStringCommand {
    type: 'SendKeyString';
    target: string;
    key: string;
}

export interface SendNavigationCommand {
    type: 'SendNavigation';
    target: string;
    nav: string;
}

export interface SetCapabilitiesCommand {
    type: 'SetCapabilities';
    target: string;
    gyroscope: boolean;
    orientation: boolean;
}

export interface ConfigureSensorCommand {
    type: 'ConfigureSensor';
    target: string;
    sensor: Sensor;
    enabled?: boolean | null | undefined;
    intervalMs?: number | null | undefined;
}

export interface SetReliabilityCommand {
    type: 'SetReliability';
    target: string;
    touch: Reliability;
    sensors: Reliability;
}

export interface SetControlModeCommand {
    type: 'SetControlMode';
    target: string;
    mode: ControlMode;
    text?: string | null | undefined;
}

export interface VibrateCommand {
    type: 'Vibrate';
    target: string;
}

export interface PauseCommand {
    type: 'Pause';
    target: string;
}

export interface PingCommand {
    type: 'Ping';
    target: string;
}

export interface RequestControlSchemeCommand {
    type: 'RequestControlScheme';
    target: string;
    width: number;
    height: number;
}

export interface SendControlSchemeCommand {
    type: 'SendControlScheme';
    target: string;
    xml: Uint8Array;
}

export interface SendControlSchemeUpdateCommand {
    type: 'SendControlSchemeUpdate';
    target: string;
    xml: Uint8Array;
}

export interface LoadSchemeCommand {
    type: 'LoadScheme';
    index: number;
    xml: Uint8Array;
    forScreen?: Screen | null | undefined;
}

export interface AssignSchemeCommand {
    type: 'AssignScheme';
    device: string;
    index: number;
}

export interface BeginSchemeCommand {
    type: 'BeginScheme';
    index: number;
    width: number;
    height: number;
    orientation: string;
    touchEnabled: boolean;
    accelerometerEnabled: boolean;
    sample: string;
    forScreen?: Screen | null | undefined;
}

export interface AddImageCommand {
    type: 'AddImage';
    index: number;
    name: string;
    rect: Rect;
    artwork: Uint8Array;
}

export interface AddButtonCommand {
    type: 'AddButton';
    index: number;
    name: string;
    handler: string;
    rect: Rect;
    up: Uint8Array;
    down: Uint8Array;
}

export interface AddDPadCommand {
    type: 'AddDPad';
    index: number;
    name: string;
    handler: string;
    rect: Rect;
    states: Uint8Array[];
    deadzone: number;
    radial: boolean;
}

export interface AddTextCommand {
    type: 'AddText';
    index: number;
    name: string;
    rect: Rect;
    text: string;
    size: number;
    color: number;
}

export interface SetRectCommand {
    type: 'SetRect';
    index: number;
    name: string;
    rect: Rect;
}

export interface SetHitRectCommand {
    type: 'SetHitRect';
    index: number;
    name: string;
    rect: Rect;
}

export interface SetObjectHiddenCommand {
    type: 'SetObjectHidden';
    index: number;
    name: string;
    hidden: boolean;
}

export interface SetObjectPageCommand {
    type: 'SetObjectPage';
    index: number;
    name: string;
    page: number;
}

export interface ShowPageCommand {
    type: 'ShowPage';
    index: number;
    page: number;
}

export interface SetSamplingModeCommand {
    type: 'SetSamplingMode';
    index: number;
    name: string;
    mode: string;
}

export interface ClearHitRectCommand {
    type: 'ClearHitRect';
    index: number;
    name: string;
}

export interface SetColorCommand {
    type: 'SetColor';
    index: number;
    name: string;
    color: number;
}

export interface SetTextSizeCommand {
    type: 'SetTextSize';
    index: number;
    name: string;
    size: number;
}

export interface SetDeadzoneCommand {
    type: 'SetDeadzone';
    index: number;
    name: string;
    deadzone: number;
}

export interface SetRadialCommand {
    type: 'SetRadial';
    index: number;
    name: string;
    radial: boolean;
}

export interface RemoveMenuOptionCommand {
    type: 'RemoveMenuOption';
    index: number;
    title: string;
}

export interface SetObjectTextCommand {
    type: 'SetObjectText';
    index: number;
    name: string;
    text: string;
}

export interface ReplaceArtworkCommand {
    type: 'ReplaceArtwork';
    index: number;
    name: string;
    asset: string;
    artwork: Uint8Array;
}

export interface RemoveObjectCommand {
    type: 'RemoveObject';
    index: number;
    name: string;
}

export interface AddMenuOptionCommand {
    type: 'AddMenuOption';
    index: number;
    title: string;
    event: string;
    closeOnSelect: boolean;
    icon: number;
}

export interface SendSchemeChangesCommand {
    type: 'SendSchemeChanges';
    target: string;
    index?: number | null | undefined;
}

export interface PeerReachableCommand {
    type: 'PeerReachable';
    device: DeviceCore;
}

export interface ControlSchemeParsedCommand {
    type: 'ControlSchemeParsed';
    target: string;
}

export interface StoreCookieCommand {
    type: 'StoreCookie';
    target: string;
    name: string;
    value: string;
}

export interface RequestCookieCommand {
    type: 'RequestCookie';
    target: string;
    name: string;
}

export interface SendCookieCommand {
    type: 'SendCookie';
    target: string;
    name: string;
    value: string;
}

export interface UpdateWalletCommand {
    type: 'UpdateWallet';
    target: string;
}

export interface PromptTrialUpsellCommand {
    type: 'PromptTrialUpsell';
    target: string;
}

export interface WaitForNewHostCommand {
    type: 'WaitForNewHost';
    target: string;
    hostDeviceId: string;
}

export type Command =
    | RawCommand
    | SendObjectCommand
    | InvokeCommand
    | RelayCommand
    | ApproveRegistrationCommand
    | DenyRegistrationCommand
    | PeerGoneCommand
    | RegisterCommand
    | RequestHostListCommand
    | UpdateHostInfoCommand
    | UnregisterCommand
    | SetHostVisibleCommand
    | ConnectToHostCommand
    | ReportConnectionFailedCommand
    | DeclareTouchCommand
    | TouchInputCommand
    | SendTouchCommand
    | SendAccelCommand
    | SendGyroCommand
    | SendOrientationCommand
    | SendDPadCommand
    | SendButtonCommand
    | SendMenuEventCommand
    | SendKeyStringCommand
    | SendNavigationCommand
    | SetCapabilitiesCommand
    | ConfigureSensorCommand
    | SetReliabilityCommand
    | SetControlModeCommand
    | VibrateCommand
    | PauseCommand
    | PingCommand
    | RequestControlSchemeCommand
    | SendControlSchemeCommand
    | SendControlSchemeUpdateCommand
    | LoadSchemeCommand
    | AssignSchemeCommand
    | BeginSchemeCommand
    | AddImageCommand
    | AddButtonCommand
    | AddDPadCommand
    | AddTextCommand
    | SetRectCommand
    | SetHitRectCommand
    | SetObjectHiddenCommand
    | SetObjectPageCommand
    | ShowPageCommand
    | SetSamplingModeCommand
    | ClearHitRectCommand
    | SetColorCommand
    | SetTextSizeCommand
    | SetDeadzoneCommand
    | SetRadialCommand
    | RemoveMenuOptionCommand
    | SetObjectTextCommand
    | ReplaceArtworkCommand
    | RemoveObjectCommand
    | AddMenuOptionCommand
    | SendSchemeChangesCommand
    | PeerReachableCommand
    | ControlSchemeParsedCommand
    | StoreCookieCommand
    | RequestCookieCommand
    | SendCookieCommand
    | UpdateWalletCommand
    | PromptTrialUpsellCommand
    | WaitForNewHostCommand;

export interface BMVersion {
    major: number;
    minor: number;
    build: number;
}

export interface HandshakeView {
    type: 'Handshake';
    current: BMVersion;
    minimum: BMVersion;
}

/** A packet with its message left in decoded form. */
export interface PacketView {
    type: 'Packet';
    sequence?: number;
    channel?: ChannelType;
    timestamp?: number;
    rtt?: number;
    packetType?: PacketType;
    deviceType?: DeviceType;
    deviceId?: string;
    deviceName?: string;
    message?: BMObject | null | undefined;
}

/**
 * Anything that can arrive on a connection. Not every frame is a BMPacket:
 * the version handshake is length prefixed like one but carries two version
 * fields instead of an object, and it is the first thing either side sends.
 */
export type WireView =
    | HandshakeView
    | PacketView;

export interface DeviceRecord {
    core: DeviceCore;
    info: BMRegistryInfo | undefined;
}

export interface PeerSeenEvent {
    type: 'PeerSeen';
    record: DeviceRecord;
}

export interface PeerConnectedEvent {
    type: 'PeerConnected';
    record: DeviceRecord;
    udpPort: number;
}

export interface PeerGoneEvent {
    type: 'PeerGone';
    deviceId: string;
}

export interface ConnectionFailedEvent {
    type: 'ConnectionFailed';
    deviceId: string;
}

export interface PeerRegisteredEvent {
    type: 'PeerRegistered';
    info: BMRegistryInfo;
    domain: string | undefined;
    success: boolean;
}

export interface RegistrationResultEvent {
    type: 'RegistrationResult';
    success: boolean;
}

export interface HostInfoUpdateResultEvent {
    type: 'HostInfoUpdateResult';
    success: boolean;
}

export interface UnregistrationResultEvent {
    type: 'UnregistrationResult';
    success: boolean;
}

export interface RegistrationPendingEvent {
    type: 'RegistrationPending';
    info: BMRegistryInfo;
    domain: string | undefined;
}

export interface SlotAssignedEvent {
    type: 'SlotAssigned';
    info: BMRegistryInfo;
}

export interface HostConnectedEvent {
    type: 'HostConnected';
    info: BMRegistryInfo;
}

export interface HostUpdatedEvent {
    type: 'HostUpdated';
    info: BMRegistryInfo;
}

export interface HostDisconnectedEvent {
    type: 'HostDisconnected';
    info: BMRegistryInfo;
}

export interface HostListEvent {
    type: 'HostList';
    infos: BMRegistryInfo[];
}

export interface DeviceConnectRequestedEvent {
    type: 'DeviceConnectRequested';
    info: BMRegistryInfo;
}

export interface RelayedEvent {
    type: 'Relayed';
    sender: string | undefined;
    destination: string;
    method: string;
    returnMethod: string | undefined;
    params: Value[];
}

export interface DeviceKilledEvent {
    type: 'DeviceKilled';
    deviceId: string;
}

export interface TouchEvent {
    type: 'Touch';
    sender: string;
    touches: Touch[];
}

export interface AccelEvent {
    type: 'Accel';
    sender: string;
    x: number;
    y: number;
    z: number;
}

export interface GyroEvent {
    type: 'Gyro';
    sender: string;
    x: number;
    y: number;
    z: number;
}

export interface OrientationEvent {
    type: 'Orientation';
    sender: string;
    x: number;
    y: number;
    z: number;
    w: number;
}

export interface DPadEvent {
    type: 'DPad';
    sender: string;
    x: number;
    y: number;
}

export interface ButtonEvent {
    type: 'Button';
    sender: string;
    handler: string;
    pressed: boolean;
}

export interface MenuEvent {
    type: 'Menu';
    sender: string;
    event: string;
}

export interface KeyStringEvent {
    type: 'KeyString';
    sender: string;
    key: string;
}

export interface NavigationEvent {
    type: 'Navigation';
    sender: string;
    nav: string;
}

export interface CapabilitiesEvent {
    type: 'Capabilities';
    sender: string;
    gyroscope: boolean;
    orientation: boolean;
}

export interface ControlConfigEvent {
    type: 'ControlConfig';
    touchEnabled: boolean | undefined;
    accelEnabled: boolean | undefined;
    gyroEnabled: boolean | undefined;
    orientationEnabled: boolean | undefined;
    touchIntervalMs: number | undefined;
    accelIntervalMs: number | undefined;
    gyroIntervalMs: number | undefined;
    orientationIntervalMs: number | undefined;
    controlMode: ControlMode | undefined;
    portalId: string | undefined;
    returnAppId: string | undefined;
    startString: string | undefined;
}

export interface VibrateEvent {
    type: 'Vibrate';
    sender: string;
}

export interface PauseEvent {
    type: 'Pause';
    sender: string;
}

export interface ControlSchemeRequestedEvent {
    type: 'ControlSchemeRequested';
    sender: string;
    width: number;
    height: number;
    requester: string;
    answered: boolean;
    index: number | undefined;
}

export interface ControlSchemeParsedEvent {
    type: 'ControlSchemeParsed';
    sender: string;
    deviceId: string;
}

export interface CookieRequestedEvent {
    type: 'CookieRequested';
    sender: string;
    name: string;
}

export interface CookieStoredEvent {
    type: 'CookieStored';
    sender: string;
    name: string;
    value: string;
}

export interface CookieEvent {
    type: 'Cookie';
    sender: string;
    name: string;
    value: string;
}

export interface InvokeEvent {
    type: 'Invoke';
    sender: string | undefined;
    method: string;
    returnMethod: string | undefined;
    params: Value[];
}

export interface ChunkProgressEvent {
    type: 'ChunkProgress';
    deviceId: string;
    setId: string;
    current: number;
    total: number;
}

export interface ChunkCompleteEvent {
    type: 'ChunkComplete';
    deviceId: string;
    setId: string;
    blob: Uint8Array;
}

export type Event =
    | PeerSeenEvent
    | PeerConnectedEvent
    | PeerGoneEvent
    | ConnectionFailedEvent
    | PeerRegisteredEvent
    | RegistrationResultEvent
    | HostInfoUpdateResultEvent
    | UnregistrationResultEvent
    | RegistrationPendingEvent
    | SlotAssignedEvent
    | HostConnectedEvent
    | HostUpdatedEvent
    | HostDisconnectedEvent
    | HostListEvent
    | DeviceConnectRequestedEvent
    | RelayedEvent
    | DeviceKilledEvent
    | TouchEvent
    | AccelEvent
    | GyroEvent
    | OrientationEvent
    | DPadEvent
    | ButtonEvent
    | MenuEvent
    | KeyStringEvent
    | NavigationEvent
    | CapabilitiesEvent
    | ControlConfigEvent
    | VibrateEvent
    | PauseEvent
    | ControlSchemeRequestedEvent
    | ControlSchemeParsedEvent
    | CookieRequestedEvent
    | CookieStoredEvent
    | CookieEvent
    | InvokeEvent
    | ChunkProgressEvent
    | ChunkCompleteEvent;

export interface StreamVia {
    type: 'Stream';
}

export interface DatagramVia {
    type: 'Datagram';
    address: string;
    port: number;
}

/** Which path an outgoing message is built for, and where that path leads. */
export type Via =
    | StreamVia
    | DatagramVia;

export interface Outgoing {
    targetDeviceId: string;
    channel: ChannelType;
    reliability: Reliability;
    via: Via;
    payload: Uint8Array;
}

export interface ProcessOutput {
    events: Event[];
    outgoings: Outgoing[];
    /**
     * When the engine next wants to hear from the clock, across everything it
     * has scheduled. For a timer.
     */
    nextTimeMs: number | undefined;
    /**
     * The earliest moment a send of the kind just emitted would be accepted,
     * when that send was weighed against a cadence. For skipping calls that
     * have no chance.
     */
    nextSendMs: number | undefined;
}

export interface UpdatedOffer {
    type: 'Updated';
    scheme: Uint8Array;
    initial: boolean;
}

export interface ConsumedOffer {
    type: 'Consumed';
}

export interface NotSchemeOffer {
    type: 'NotScheme';
}

export type SchemeOffer =
    | UpdatedOffer
    | ConsumedOffer
    | NotSchemeOffer;

export interface PassthroughOutcome {
    type: 'Passthrough';
}

export interface ReceivedOutcome {
    type: 'Received';
    current: BMVersion;
    minimum: BMVersion;
    check: VersionCheck;
    reply: Uint8Array | undefined;
}

export type HandshakeOutcome =
    | PassthroughOutcome
    | ReceivedOutcome;

export interface WaitSniff {
    type: 'Wait';
}

export interface AnswerSniff {
    type: 'Answer';
}

export interface PassthroughSniff {
    type: 'Passthrough';
    data: Uint8Array;
}

/** What a policy sniffer made of the bytes it was given. */
export type Sniff =
    | WaitSniff
    | AnswerSniff
    | PassthroughSniff;

export interface LogRecord {
    seq: number;
    level: LogLevel;
    target: string;
    message: string;
}

export interface LogDrain {
    records: LogRecord[];
    dropped: number;
}

export interface VersionInfo {
    library: string;
    sdk: string;
    sdkMinimum: string;
}
