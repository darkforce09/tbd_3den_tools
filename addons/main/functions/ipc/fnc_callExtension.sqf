#include "\z\tbd_3den_tools\addons\main\script_component.hpp"
/*
    File: fnc_callExtension.sqf
    Author: Darkforce
    Description:
        Invokes the tbd_3den_tools native extension via RVExtensionArgs with
        JSON request/response envelopes and transparent UTF-8 chunk reassembly.
    Parameter(s):
        _method (String): "<subsystem>.<action>" method name (e.g. "db.read")
        _params (HashMap): Optional JSON object parameters
    Returns:
        Array: [_ok (Boolean), _data (Any), _error (HashMap)]
*/

params [
    ["_method", "", [""]],
    ["_params", createHashMap, [createHashMap]]
];

private _jsonArgs = toJSON _params;
(EXTENSION_NAME callExtension [_method, [_jsonArgs]]) params ["_rawOutput", "_returnCode", "_extCode"];

// Engine error code 0 = NO_ERROR, 301 = EXECUTION_WARNING_TAKES_TOO_LONG (valid output still returned).
if (!(_extCode in [0, 301]) || {_rawOutput == ""}) exitWith {
    if !(STATE get "extensionWarned") then {
        STATE set ["extensionWarned", true];
        [
            localize LSTRING(Err_ExtensionMissing_Body),
            localize LSTRING(Err_ExtensionMissing_Title),
            "OK"
        ] spawn BIS_fnc_guiMessage;
        diag_log text format ["[TBD 3den Tools] Extension '%1' unavailable (extCode=%2).", EXTENSION_NAME, _extCode];
    };
    private _err = createHashMapFromArray [
        ["code", "extension_not_loaded"],
        ["message", localize LSTRING(Err_ExtensionMissing_Short)]
    ];
    [false, nil, _err]
};

private _envelope = fromJSON _rawOutput;
if (isNil "_envelope" || {!(_envelope isEqualType createHashMap)}) exitWith {
    private _err = createHashMapFromArray [
        ["code", "invalid_response_json"],
        ["message", _rawOutput]
    ];
    [false, nil, _err]
};

private _ok = _envelope getOrDefault ["ok", false];
private _status = _envelope getOrDefault ["status", "error"];

if (!_ok || {_status == "error"}) exitWith {
    private _defaultErr = createHashMapFromArray [
        ["code", "unknown_error"],
        ["message", "Extension returned an error"]
    ];
    private _err = _envelope getOrDefault ["error", _defaultErr];
    [false, nil, _err]
};

if (_status == "chunked") exitWith {
    private _transfer = _envelope getOrDefault ["transfer", createHashMap];
    private _transferId = _transfer getOrDefault ["transfer_id", ""];
    private _chunkCount = _transfer getOrDefault ["chunk_count", 0];

    private _parts = [];
    private _chunkError = createHashMap;
    private _failed = false;

    for "_idx" from 0 to (_chunkCount - 1) do {
        (EXTENSION_NAME callExtension ["chunk.fetch", [_transferId, _idx]]) params ["_chunkPart", "_chunkRetCode", "_chunkExtCode"];
        if (!(_chunkExtCode in [0, 301]) || {_chunkRetCode != 0}) exitWith {
            _failed = true;
            private _errEnv = fromJSON _chunkPart;
            if (!isNil "_errEnv" && {_errEnv isEqualType createHashMap}) then {
                _chunkError = _errEnv getOrDefault ["error", createHashMapFromArray [["code", "chunk_fetch_failed"], ["message", _chunkPart]]];
            } else {
                _chunkError = createHashMapFromArray [["code", "chunk_fetch_failed"], ["message", _chunkPart]];
            };
        };
        _parts pushBack _chunkPart;
    };

    if (_failed) exitWith {
        [false, nil, _chunkError]
    };

    private _fullJson = _parts joinString "";
    private _decodedData = fromJSON _fullJson;
    [true, _decodedData, createHashMap]
};

[true, _envelope get "data", createHashMap]
