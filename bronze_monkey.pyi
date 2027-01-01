# SPDX-License-Identifier: MPL-2.0
# Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

# Type stub for the compiled bronze_monkey module.
#
# Every choice crosses as its integer code. The IntEnums below name the codes:
# pass a member or a code in, and wrap a code that comes back to get a member,
# for example DeviceType(record["core"]["device_type"]).

from enum import IntEnum
from typing import Literal, TypedDict, Union

from typing_extensions import NotRequired

__version__: str
MAX_MESSAGE_LEN: int

class Error(Exception):
    """What every call raises when the library refuses it.

    Only the subclasses below are raised, one for each code.
    """

    code: ErrorCode

class Engine:
    def __init__(self, device: DeviceCore) -> None: ...
    def configure(self, config: EngineConfig) -> None: ...
    def pending_registrations(self) -> list[BMRegistryInfo]: ...
    def registry(self) -> list[DeviceRecord]: ...
    def process_incoming(
        self, data: bytes, arrival: Arrival | None = None
    ) -> ProcessOutput: ...
    def handle_time(self, now_ms: int) -> ProcessOutput: ...
    def emit(self, command: Command, now_ms: int | None = None) -> ProcessOutput: ...
    def register_button_handlers(self, handlers: list[str]) -> None: ...
    def clear_button_handlers(self) -> None: ...

class SchemeAssembler:
    def __init__(self) -> None: ...
    def offer(self, set_id: str, blob: bytes) -> SchemeOffer: ...
    def current(self) -> bytes | None: ...
    def reset(self) -> None: ...

class Framer:
    def __init__(self, max_len: int | None = None) -> None: ...
    @property
    def max_len(self) -> int: ...
    def feed(self, data: bytes) -> list[bytes]: ...
    def reset(self) -> None: ...
    @property
    def pending(self) -> int: ...

class PolicySniffer:
    def __init__(self) -> None: ...
    def feed(self, data: bytes) -> Sniff: ...
    @property
    def is_watching(self) -> bool: ...
    def hung_up(self) -> bool: ...
    def reset(self) -> None: ...

class Handshaker:
    def __init__(
        self,
        role: LinkRole | int,
        current: tuple[int, int, int] | None = None,
        minimum: tuple[int, int, int] | None = None,
    ) -> None: ...
    def on_connect(self) -> bytes: ...
    def on_message(self, data: bytes) -> HandshakeOutcome: ...
    @property
    def is_complete(self) -> bool: ...
    def reset(self) -> None: ...

def handshake(
    current: tuple[int, int, int] | None = None,
    minimum: tuple[int, int, int] | None = None,
) -> bytes: ...
def version_info() -> VersionInfo: ...
def parse_control_scheme_xml(xml_data: str) -> bytes: ...
def inspect_wire(data: bytes) -> WireView: ...
def build_wire(view: WireView) -> bytes: ...
def frame(message: bytes) -> bytes: ...
def is_policy_request(data: bytes) -> bool: ...
def policy_response() -> bytes: ...
def configure_logging(level: LogLevel | int, capacity: int) -> bool: ...
def set_log_level(level: LogLevel | int) -> None: ...
def take_logs() -> LogDrain: ...
def generate_device_id() -> str: ...
def generate_app_id() -> str: ...

# Everything below is generated from the Rust types. Do not edit by hand.
# Run: UPDATE_BINDINGS=1 cargo test bindings

class DeviceType(IntEnum):
    ANY = 0
    UNITY = 1
    IPHONE = 2
    FLASH = 3
    ANDROID = 4
    NATIVE = 5
    PALM = 6
    SERVER = 7

class BMAddress(TypedDict):
    address: str
    unreliable_port: int
    reliable_port: int

class DeviceCore(TypedDict):
    device_id: str
    device_name: str
    device_type: DeviceType | int
    address: NotRequired[BMAddress | None]

class EngineConfig(TypedDict):
    server: NotRequired[bool]
    """This can be used for games or controllers with a built-in server.
    A server device must always serve, no matter what.
    """
    opens_sessions: NotRequired[bool]
    """Whether the engine opens game sessions itself once a game acknowledges
    the connection. Needs a screen, since it asks for a control scheme.
    """
    gyroscope: NotRequired[bool]
    orientation: NotRequired[bool]
    screen_width: NotRequired[int]
    screen_height: NotRequired[int]
    approves_registrations: NotRequired[bool]
    """Whether a registry lets devices in without being asked."""
    datagrams: NotRequired[bool]
    """Whether the caller has an unreliable path it can write to. Leaving this
    false means every message comes back framed for a stream, which every
    peer accepts. It says nothing about owning a socket: a transport that
    relays to one elsewhere still has the path.
    """
    max_chunk_bytes: NotRequired[int]

class Arrival(TypedDict):
    """What a transport knows about bytes it just received.

    Every field is optional: a transport that carries no addressing of its own
    has nothing to say and leaves them all out.
    """
    source: NotRequired[str | None]
    datagram: NotRequired[bool]
    now_ms: NotRequired[int | None]

class ChannelType(IntEnum):
    BROADCAST = 0
    ACCELERATION = 1
    TOUCH = 2
    MESSAGE = 3
    STRING = 4
    BYTES = 5
    GYRO = 6
    ORIENTATION = 7
    DPAD = 8

class Reliability(IntEnum):
    UNRELIABLE = 0
    RELIABLE_UNORDERED = 1
    RELIABLE_ORDERED = 2

StringValue = TypedDict("StringValue", {"String": str})

BoolValue = TypedDict("BoolValue", {"Bool": bool})

I16Value = TypedDict("I16Value", {"I16": int})

U16Value = TypedDict("U16Value", {"U16": int})

I32Value = TypedDict("I32Value", {"I32": int})

U32Value = TypedDict("U32Value", {"U32": int})

F32Value = TypedDict("F32Value", {"F32": float})

F64Value = TypedDict("F64Value", {"F64": float})

ObjectValue = TypedDict("ObjectValue", {"Object": BMObject})

Value = Union[
    StringValue,
    BoolValue,
    I16Value,
    U16Value,
    I32Value,
    U32Value,
    F32Value,
    F64Value,
    ObjectValue,
]

class BMArray(TypedDict):
    items: list[Value]

class BMRegistryInfo(TypedDict):
    slot_id: int
    app_id: str
    current_players: NotRequired[int | None]
    max_players: NotRequired[int | None]
    device: DeviceCore
    device_address: BMAddress

class Acceleration(TypedDict):
    x: float
    y: float
    z: float

class TouchState(IntEnum):
    BEGAN = 1
    MOVED = 2
    STATIONARY = 3
    ENDED = 4
    CANCELLED = 5

class Touch(TypedDict):
    id: int
    x: float
    y: float
    screen_width: int
    screen_height: int
    state: TouchState | int

class TouchSet(TypedDict):
    touches: list[Touch]

class AckPacket(TypedDict):
    device: DeviceCore
    device_address: BMAddress

class Ping(TypedDict):
    device_id: str
    address: BMAddress

class StringLiteral(TypedDict):
    value: str

class BMByteChunk(TypedDict):
    set_id: str
    start_byte: int
    chunk_size: int
    total_size: int
    data: bytes

class BMGyro(TypedDict):
    x: float
    y: float
    z: float

class Orientation(TypedDict):
    x: float
    y: float
    z: float
    w: float

class DPadUpdate(TypedDict):
    x: int
    y: int

class BMInvoke(TypedDict):
    id: int
    method: str
    return_method: NotRequired[str | None]
    params: list[Value]

BMArrayObject = TypedDict("BMArrayObject", {"BMArray": BMArray})

BMAddressObject = TypedDict("BMAddressObject", {"BMAddress": BMAddress})

BMRegistryInfoObject = TypedDict("BMRegistryInfoObject", {"BMRegistryInfo": BMRegistryInfo})

AccelerationObject = TypedDict("AccelerationObject", {"Acceleration": Acceleration})

TouchSetObject = TypedDict("TouchSetObject", {"TouchSet": TouchSet})

AckPacketObject = TypedDict("AckPacketObject", {"AckPacket": AckPacket})

PingObject = TypedDict("PingObject", {"Ping": Ping})

StringLiteralObject = TypedDict("StringLiteralObject", {"StringLiteral": StringLiteral})

ShakeObject = TypedDict("ShakeObject", {"Shake": None})

BMByteChunkObject = TypedDict("BMByteChunkObject", {"BMByteChunk": BMByteChunk})

BMGyroObject = TypedDict("BMGyroObject", {"BMGyro": BMGyro})

OrientationObject = TypedDict("OrientationObject", {"Orientation": Orientation})

DPadUpdateObject = TypedDict("DPadUpdateObject", {"DPadUpdate": DPadUpdate})

BMInvokeObject = TypedDict("BMInvokeObject", {"BMInvoke": BMInvoke})

BMParameterObject = TypedDict("BMParameterObject", {"BMParameter": Value})

BMObject = Union[
    BMArrayObject,
    BMAddressObject,
    BMRegistryInfoObject,
    AccelerationObject,
    TouchSetObject,
    AckPacketObject,
    PingObject,
    StringLiteralObject,
    ShakeObject,
    BMByteChunkObject,
    BMGyroObject,
    OrientationObject,
    DPadUpdateObject,
    BMInvokeObject,
    BMParameterObject,
]

class TouchPhase(IntEnum):
    BEGAN = 1
    MOVED = 2
    ENDED = 4
    CANCELLED = 5

class PointerInput(TypedDict):
    type: Literal["Pointer"]
    id: int
    x: float
    y: float
    phase: TouchPhase | int
    screen_width: int
    screen_height: int

class CancelAllInput(TypedDict):
    type: Literal["CancelAll"]

TouchInput = Union[
    PointerInput,
    CancelAllInput,
]

class Sensor(IntEnum):
    TOUCH = 0
    ACCEL = 1
    GYRO = 2
    ORIENTATION = 3

class ControlMode(IntEnum):
    GAME = 0
    TEXT = 1
    NAV = 2
    WAIT = 3

class Screen(TypedDict):
    width: int
    height: int

class Rect(TypedDict):
    """A rectangle in design pixels, which is what a game thinks in. Normalised to
    the fractions the wire carries when the object is added.
    """
    left: float
    top: float
    width: float
    height: float

class RawCommand(TypedDict):
    type: Literal["Raw"]
    target: str
    channel: ChannelType | int
    reliability: Reliability | int
    payload: bytes

class SendObjectCommand(TypedDict):
    type: Literal["SendObject"]
    target: str
    object: BMObject
    channel: NotRequired[ChannelType | int | None]
    reliability: NotRequired[Reliability | int | None]

class InvokeCommand(TypedDict):
    type: Literal["Invoke"]
    target: str
    method: str
    return_method: NotRequired[str | None]
    params: list[Value]

class RelayCommand(TypedDict):
    type: Literal["Relay"]
    target: str
    destination: BMRegistryInfo
    method: str
    return_method: NotRequired[str | None]
    params: list[Value]

class ApproveRegistrationCommand(TypedDict):
    type: Literal["ApproveRegistration"]
    device_id: str

class DenyRegistrationCommand(TypedDict):
    type: Literal["DenyRegistration"]
    device_id: str

class PeerGoneCommand(TypedDict):
    type: Literal["PeerGone"]
    device_id: str

class RegisterCommand(TypedDict):
    type: Literal["Register"]
    target: str
    info: BMRegistryInfo
    domain: NotRequired[str | None]
    return_method: NotRequired[str | None]

class RequestHostListCommand(TypedDict):
    type: Literal["RequestHostList"]
    target: str
    return_method: NotRequired[str | None]

class UpdateHostInfoCommand(TypedDict):
    type: Literal["UpdateHostInfo"]
    target: str
    info: BMRegistryInfo
    return_method: NotRequired[str | None]

class UnregisterCommand(TypedDict):
    type: Literal["Unregister"]
    target: str
    return_method: NotRequired[str | None]

class SetHostVisibleCommand(TypedDict):
    type: Literal["SetHostVisible"]
    target: str
    visible: bool
    notify_everyone: bool

class ConnectToHostCommand(TypedDict):
    type: Literal["ConnectToHost"]
    target: str
    host_id: str

class ReportConnectionFailedCommand(TypedDict):
    type: Literal["ReportConnectionFailed"]
    target: str
    controller_id: str

class DeclareTouchCommand(TypedDict):
    type: Literal["DeclareTouch"]
    enabled: bool

class TouchInputCommand(TypedDict):
    type: Literal["TouchInput"]
    target: str
    inputs: list[TouchInput]

class SendTouchCommand(TypedDict):
    type: Literal["SendTouch"]
    target: str
    touches: list[Touch]

class SendAccelCommand(TypedDict):
    type: Literal["SendAccel"]
    target: str
    x: float
    y: float
    z: float

class SendGyroCommand(TypedDict):
    type: Literal["SendGyro"]
    target: str
    x: float
    y: float
    z: float

class SendOrientationCommand(TypedDict):
    type: Literal["SendOrientation"]
    target: str
    x: float
    y: float
    z: float
    w: float

class SendDPadCommand(TypedDict):
    type: Literal["SendDPad"]
    target: str
    x: int
    y: int

class SendButtonCommand(TypedDict):
    type: Literal["SendButton"]
    target: str
    handler: str
    pressed: bool

class SendMenuEventCommand(TypedDict):
    type: Literal["SendMenuEvent"]
    target: str
    event: str

class SendKeyStringCommand(TypedDict):
    type: Literal["SendKeyString"]
    target: str
    key: str

class SendNavigationCommand(TypedDict):
    type: Literal["SendNavigation"]
    target: str
    nav: str

class SetCapabilitiesCommand(TypedDict):
    type: Literal["SetCapabilities"]
    target: str
    gyroscope: bool
    orientation: bool

class ConfigureSensorCommand(TypedDict):
    type: Literal["ConfigureSensor"]
    target: str
    sensor: Sensor | int
    enabled: NotRequired[bool | None]
    interval_ms: NotRequired[int | None]

class SetReliabilityCommand(TypedDict):
    type: Literal["SetReliability"]
    target: str
    touch: Reliability | int
    sensors: Reliability | int

class SetControlModeCommand(TypedDict):
    type: Literal["SetControlMode"]
    target: str
    mode: ControlMode | int
    text: NotRequired[str | None]

class VibrateCommand(TypedDict):
    type: Literal["Vibrate"]
    target: str

class PauseCommand(TypedDict):
    type: Literal["Pause"]
    target: str

class PingCommand(TypedDict):
    type: Literal["Ping"]
    target: str

class RequestControlSchemeCommand(TypedDict):
    type: Literal["RequestControlScheme"]
    target: str
    width: int
    height: int

class SendControlSchemeCommand(TypedDict):
    type: Literal["SendControlScheme"]
    target: str
    xml: bytes

class SendControlSchemeUpdateCommand(TypedDict):
    type: Literal["SendControlSchemeUpdate"]
    target: str
    xml: bytes

class LoadSchemeCommand(TypedDict):
    type: Literal["LoadScheme"]
    index: int
    xml: bytes
    for_screen: NotRequired[Screen | None]

class AssignSchemeCommand(TypedDict):
    type: Literal["AssignScheme"]
    device: str
    index: int

class BeginSchemeCommand(TypedDict):
    type: Literal["BeginScheme"]
    index: int
    width: int
    height: int
    orientation: str
    touch_enabled: bool
    accelerometer_enabled: bool
    sample: str
    for_screen: NotRequired[Screen | None]

class AddImageCommand(TypedDict):
    type: Literal["AddImage"]
    index: int
    name: str
    rect: Rect
    artwork: bytes

class AddButtonCommand(TypedDict):
    type: Literal["AddButton"]
    index: int
    name: str
    handler: str
    rect: Rect
    up: bytes
    down: bytes

class AddDPadCommand(TypedDict):
    type: Literal["AddDPad"]
    index: int
    name: str
    handler: str
    rect: Rect
    states: list[bytes]
    deadzone: float
    radial: bool

class AddTextCommand(TypedDict):
    type: Literal["AddText"]
    index: int
    name: str
    rect: Rect
    text: str
    size: float
    color: int

class SetRectCommand(TypedDict):
    type: Literal["SetRect"]
    index: int
    name: str
    rect: Rect

class SetHitRectCommand(TypedDict):
    type: Literal["SetHitRect"]
    index: int
    name: str
    rect: Rect

class SetObjectHiddenCommand(TypedDict):
    type: Literal["SetObjectHidden"]
    index: int
    name: str
    hidden: bool

class SetObjectPageCommand(TypedDict):
    type: Literal["SetObjectPage"]
    index: int
    name: str
    page: int

class ShowPageCommand(TypedDict):
    type: Literal["ShowPage"]
    index: int
    page: int

class SetSamplingModeCommand(TypedDict):
    type: Literal["SetSamplingMode"]
    index: int
    name: str
    mode: str

class ClearHitRectCommand(TypedDict):
    type: Literal["ClearHitRect"]
    index: int
    name: str

class SetColorCommand(TypedDict):
    type: Literal["SetColor"]
    index: int
    name: str
    color: int

class SetTextSizeCommand(TypedDict):
    type: Literal["SetTextSize"]
    index: int
    name: str
    size: float

class SetDeadzoneCommand(TypedDict):
    type: Literal["SetDeadzone"]
    index: int
    name: str
    deadzone: float

class SetRadialCommand(TypedDict):
    type: Literal["SetRadial"]
    index: int
    name: str
    radial: bool

class RemoveMenuOptionCommand(TypedDict):
    type: Literal["RemoveMenuOption"]
    index: int
    title: str

class SetObjectTextCommand(TypedDict):
    type: Literal["SetObjectText"]
    index: int
    name: str
    text: str

class ReplaceArtworkCommand(TypedDict):
    type: Literal["ReplaceArtwork"]
    index: int
    name: str
    asset: str
    artwork: bytes

class RemoveObjectCommand(TypedDict):
    type: Literal["RemoveObject"]
    index: int
    name: str

class AddMenuOptionCommand(TypedDict):
    type: Literal["AddMenuOption"]
    index: int
    title: str
    event: str
    close_on_select: bool
    icon: int

class SendSchemeChangesCommand(TypedDict):
    type: Literal["SendSchemeChanges"]
    target: str
    index: NotRequired[int | None]

class PeerReachableCommand(TypedDict):
    type: Literal["PeerReachable"]
    device: DeviceCore

class ControlSchemeParsedCommand(TypedDict):
    type: Literal["ControlSchemeParsed"]
    target: str

class StoreCookieCommand(TypedDict):
    type: Literal["StoreCookie"]
    target: str
    name: str
    value: str

class RequestCookieCommand(TypedDict):
    type: Literal["RequestCookie"]
    target: str
    name: str

class SendCookieCommand(TypedDict):
    type: Literal["SendCookie"]
    target: str
    name: str
    value: str

class UpdateWalletCommand(TypedDict):
    type: Literal["UpdateWallet"]
    target: str

class PromptTrialUpsellCommand(TypedDict):
    type: Literal["PromptTrialUpsell"]
    target: str

class WaitForNewHostCommand(TypedDict):
    type: Literal["WaitForNewHost"]
    target: str
    host_device_id: str

Command = Union[
    RawCommand,
    SendObjectCommand,
    InvokeCommand,
    RelayCommand,
    ApproveRegistrationCommand,
    DenyRegistrationCommand,
    PeerGoneCommand,
    RegisterCommand,
    RequestHostListCommand,
    UpdateHostInfoCommand,
    UnregisterCommand,
    SetHostVisibleCommand,
    ConnectToHostCommand,
    ReportConnectionFailedCommand,
    DeclareTouchCommand,
    TouchInputCommand,
    SendTouchCommand,
    SendAccelCommand,
    SendGyroCommand,
    SendOrientationCommand,
    SendDPadCommand,
    SendButtonCommand,
    SendMenuEventCommand,
    SendKeyStringCommand,
    SendNavigationCommand,
    SetCapabilitiesCommand,
    ConfigureSensorCommand,
    SetReliabilityCommand,
    SetControlModeCommand,
    VibrateCommand,
    PauseCommand,
    PingCommand,
    RequestControlSchemeCommand,
    SendControlSchemeCommand,
    SendControlSchemeUpdateCommand,
    LoadSchemeCommand,
    AssignSchemeCommand,
    BeginSchemeCommand,
    AddImageCommand,
    AddButtonCommand,
    AddDPadCommand,
    AddTextCommand,
    SetRectCommand,
    SetHitRectCommand,
    SetObjectHiddenCommand,
    SetObjectPageCommand,
    ShowPageCommand,
    SetSamplingModeCommand,
    ClearHitRectCommand,
    SetColorCommand,
    SetTextSizeCommand,
    SetDeadzoneCommand,
    SetRadialCommand,
    RemoveMenuOptionCommand,
    SetObjectTextCommand,
    ReplaceArtworkCommand,
    RemoveObjectCommand,
    AddMenuOptionCommand,
    SendSchemeChangesCommand,
    PeerReachableCommand,
    ControlSchemeParsedCommand,
    StoreCookieCommand,
    RequestCookieCommand,
    SendCookieCommand,
    UpdateWalletCommand,
    PromptTrialUpsellCommand,
    WaitForNewHostCommand,
]

class BMVersion(TypedDict):
    major: int
    minor: int
    build: int

class PacketType(IntEnum):
    DATA = 0
    PING = 1
    ACK = 2
    ECHO = 3
    ANALYSIS = 4
    KEEP_ALIVE = 5

class HandshakeView(TypedDict):
    type: Literal["Handshake"]
    current: BMVersion
    minimum: BMVersion

class PacketView(TypedDict):
    """A packet with its message left in decoded form."""
    type: Literal["Packet"]
    sequence: NotRequired[int]
    channel: NotRequired[ChannelType | int]
    timestamp: NotRequired[float]
    rtt: NotRequired[float]
    packet_type: NotRequired[PacketType | int]
    device_type: NotRequired[DeviceType | int]
    device_id: NotRequired[str]
    device_name: NotRequired[str]
    message: NotRequired[BMObject | None]

# Anything that can arrive on a connection. Not every frame is a BMPacket:
# the version handshake is length prefixed like one but carries two version
# fields instead of an object, and it is the first thing either side sends.
WireView = Union[
    HandshakeView,
    PacketView,
]

class LinkRole(IntEnum):
    INITIATOR = 0
    RESPONDER = 1

class LogLevel(IntEnum):
    ERROR = 1
    WARN = 2
    INFO = 3
    DEBUG = 4
    TRACE = 5

class DeviceRecord(TypedDict):
    core: DeviceCore
    info: BMRegistryInfo | None

class PeerSeenEvent(TypedDict):
    type: Literal["PeerSeen"]
    record: DeviceRecord

class PeerConnectedEvent(TypedDict):
    type: Literal["PeerConnected"]
    record: DeviceRecord
    udp_port: int

class PeerGoneEvent(TypedDict):
    type: Literal["PeerGone"]
    device_id: str

class ConnectionFailedEvent(TypedDict):
    type: Literal["ConnectionFailed"]
    device_id: str

class PeerRegisteredEvent(TypedDict):
    type: Literal["PeerRegistered"]
    info: BMRegistryInfo
    domain: str | None
    success: bool

class RegistrationResultEvent(TypedDict):
    type: Literal["RegistrationResult"]
    success: bool

class HostInfoUpdateResultEvent(TypedDict):
    type: Literal["HostInfoUpdateResult"]
    success: bool

class UnregistrationResultEvent(TypedDict):
    type: Literal["UnregistrationResult"]
    success: bool

class RegistrationPendingEvent(TypedDict):
    type: Literal["RegistrationPending"]
    info: BMRegistryInfo
    domain: str | None

class SlotAssignedEvent(TypedDict):
    type: Literal["SlotAssigned"]
    info: BMRegistryInfo

class HostConnectedEvent(TypedDict):
    type: Literal["HostConnected"]
    info: BMRegistryInfo

class HostUpdatedEvent(TypedDict):
    type: Literal["HostUpdated"]
    info: BMRegistryInfo

class HostDisconnectedEvent(TypedDict):
    type: Literal["HostDisconnected"]
    info: BMRegistryInfo

class HostListEvent(TypedDict):
    type: Literal["HostList"]
    infos: list[BMRegistryInfo]

class DeviceConnectRequestedEvent(TypedDict):
    type: Literal["DeviceConnectRequested"]
    info: BMRegistryInfo

class RelayedEvent(TypedDict):
    type: Literal["Relayed"]
    sender: str | None
    destination: str
    method: str
    return_method: str | None
    params: list[Value]

class DeviceKilledEvent(TypedDict):
    type: Literal["DeviceKilled"]
    device_id: str

class TouchEvent(TypedDict):
    type: Literal["Touch"]
    sender: str
    touches: list[Touch]

class AccelEvent(TypedDict):
    type: Literal["Accel"]
    sender: str
    x: float
    y: float
    z: float

class GyroEvent(TypedDict):
    type: Literal["Gyro"]
    sender: str
    x: float
    y: float
    z: float

class OrientationEvent(TypedDict):
    type: Literal["Orientation"]
    sender: str
    x: float
    y: float
    z: float
    w: float

class DPadEvent(TypedDict):
    type: Literal["DPad"]
    sender: str
    x: int
    y: int

class ButtonEvent(TypedDict):
    type: Literal["Button"]
    sender: str
    handler: str
    pressed: bool

class MenuEvent(TypedDict):
    type: Literal["Menu"]
    sender: str
    event: str

class KeyStringEvent(TypedDict):
    type: Literal["KeyString"]
    sender: str
    key: str

class NavigationEvent(TypedDict):
    type: Literal["Navigation"]
    sender: str
    nav: str

class CapabilitiesEvent(TypedDict):
    type: Literal["Capabilities"]
    sender: str
    gyroscope: bool
    orientation: bool

class ControlConfigEvent(TypedDict):
    type: Literal["ControlConfig"]
    touch_enabled: bool | None
    accel_enabled: bool | None
    gyro_enabled: bool | None
    orientation_enabled: bool | None
    touch_interval_ms: int | None
    accel_interval_ms: int | None
    gyro_interval_ms: int | None
    orientation_interval_ms: int | None
    control_mode: ControlMode | int | None
    portal_id: str | None
    return_app_id: str | None
    start_string: str | None

class VibrateEvent(TypedDict):
    type: Literal["Vibrate"]
    sender: str

class PauseEvent(TypedDict):
    type: Literal["Pause"]
    sender: str

class ControlSchemeRequestedEvent(TypedDict):
    type: Literal["ControlSchemeRequested"]
    sender: str
    width: int
    height: int
    requester: str
    answered: bool
    index: int | None

class ControlSchemeParsedEvent(TypedDict):
    type: Literal["ControlSchemeParsed"]
    sender: str
    device_id: str

class CookieRequestedEvent(TypedDict):
    type: Literal["CookieRequested"]
    sender: str
    name: str

class CookieStoredEvent(TypedDict):
    type: Literal["CookieStored"]
    sender: str
    name: str
    value: str

class CookieEvent(TypedDict):
    type: Literal["Cookie"]
    sender: str
    name: str
    value: str

class InvokeEvent(TypedDict):
    type: Literal["Invoke"]
    sender: str | None
    method: str
    return_method: str | None
    params: list[Value]

class ChunkProgressEvent(TypedDict):
    type: Literal["ChunkProgress"]
    device_id: str
    set_id: str
    current: int
    total: int

class ChunkCompleteEvent(TypedDict):
    type: Literal["ChunkComplete"]
    device_id: str
    set_id: str
    blob: bytes

Event = Union[
    PeerSeenEvent,
    PeerConnectedEvent,
    PeerGoneEvent,
    ConnectionFailedEvent,
    PeerRegisteredEvent,
    RegistrationResultEvent,
    HostInfoUpdateResultEvent,
    UnregistrationResultEvent,
    RegistrationPendingEvent,
    SlotAssignedEvent,
    HostConnectedEvent,
    HostUpdatedEvent,
    HostDisconnectedEvent,
    HostListEvent,
    DeviceConnectRequestedEvent,
    RelayedEvent,
    DeviceKilledEvent,
    TouchEvent,
    AccelEvent,
    GyroEvent,
    OrientationEvent,
    DPadEvent,
    ButtonEvent,
    MenuEvent,
    KeyStringEvent,
    NavigationEvent,
    CapabilitiesEvent,
    ControlConfigEvent,
    VibrateEvent,
    PauseEvent,
    ControlSchemeRequestedEvent,
    ControlSchemeParsedEvent,
    CookieRequestedEvent,
    CookieStoredEvent,
    CookieEvent,
    InvokeEvent,
    ChunkProgressEvent,
    ChunkCompleteEvent,
]

class StreamVia(TypedDict):
    type: Literal["Stream"]

class DatagramVia(TypedDict):
    type: Literal["Datagram"]
    address: str
    port: int

# Which path an outgoing message is built for, and where that path leads.
Via = Union[
    StreamVia,
    DatagramVia,
]

class Outgoing(TypedDict):
    target_device_id: str
    channel: ChannelType | int
    reliability: Reliability | int
    via: Via
    payload: bytes

class ProcessOutput(TypedDict):
    events: list[Event]
    outgoings: list[Outgoing]
    next_time_ms: int | None
    """When the engine next wants to hear from the clock, across everything it
    has scheduled. For a timer.
    """
    next_send_ms: int | None
    """The earliest moment a send of the kind just emitted would be accepted,
    when that send was weighed against a cadence. For skipping calls that
    have no chance.
    """

class UpdatedOffer(TypedDict):
    type: Literal["Updated"]
    scheme: bytes
    initial: bool

class ConsumedOffer(TypedDict):
    type: Literal["Consumed"]

class NotSchemeOffer(TypedDict):
    type: Literal["NotScheme"]

SchemeOffer = Union[
    UpdatedOffer,
    ConsumedOffer,
    NotSchemeOffer,
]

class VersionCheck(IntEnum):
    COMPATIBLE = 0
    LOCAL_TOO_OLD = 1
    REMOTE_TOO_OLD = 2

class PassthroughOutcome(TypedDict):
    type: Literal["Passthrough"]

class ReceivedOutcome(TypedDict):
    type: Literal["Received"]
    current: BMVersion
    minimum: BMVersion
    check: VersionCheck | int
    reply: bytes | None

HandshakeOutcome = Union[
    PassthroughOutcome,
    ReceivedOutcome,
]

class WaitSniff(TypedDict):
    type: Literal["Wait"]

class AnswerSniff(TypedDict):
    type: Literal["Answer"]

class PassthroughSniff(TypedDict):
    type: Literal["Passthrough"]
    data: bytes

# What a policy sniffer made of the bytes it was given.
Sniff = Union[
    WaitSniff,
    AnswerSniff,
    PassthroughSniff,
]

class LogRecord(TypedDict):
    seq: int
    level: LogLevel | int
    target: str
    message: str

class LogDrain(TypedDict):
    records: list[LogRecord]
    dropped: int

class VersionInfo(TypedDict):
    library: str
    sdk: str
    sdk_minimum: str

class ErrorCode(IntEnum):
    INVALID_ARGUMENT = 1
    INVALID_PAYLOAD = 2
    DEVICE_ID_REQUIRED = 3
    DEVICE_TYPE_REQUIRED = 4
    SCREEN_REQUIRED = 5
    CHUNK_SIZE = 6
    EMPTY_TARGET = 7
    UNKNOWN_DEVICE = 8
    NOT_REGISTERED = 9
    ENCODE = 10
    BAD_SCHEME = 11
    BAD_MESSAGE = 12
    MESSAGE_TOO_LONG = 13
    PANICKED = 14

class InvalidArgumentError(Error): ...
class InvalidPayloadError(Error): ...
class DeviceIdRequiredError(Error): ...
class DeviceTypeRequiredError(Error): ...
class ScreenRequiredError(Error): ...
class ChunkSizeError(Error): ...
class EmptyTargetError(Error): ...
class UnknownDeviceError(Error): ...
class NotRegisteredError(Error): ...
class EncodeError(Error): ...
class BadSchemeError(Error): ...
class BadMessageError(Error): ...
class MessageTooLongError(Error): ...
class PanickedError(Error): ...
