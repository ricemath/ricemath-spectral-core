function out = ricemath_spectralcore_call(name, outnames, spec, varargin)
    % RICEMATH_SPECTRALCORE_CALL  Call one C function of the library through the MEX gateway.
    %
    %   out = ricemath_spectralcore_call(name, outnames, spec, arg1, ...)
    %
    %   name: Rust name of the function; a single input selects the _f32 export when it exists.
    %   outnames: cell of the C field names of a struct result, or {} for a plain array.
    %   spec: one letter for each argument: r real array, c complex array, v variance struct.
    %   The function does no numeric work: it splits arguments into real slots for the gateway.
    %
    % Copyright (c) 2026 Kevin J. Rice
    if numel(spec) ~= numel(varargin)
        error('ricemath:spectralcore:invalid_input', '%s: wrong number of arguments', name);
    end
    slots = {};
    use_single = false;
    for k = 1:numel(spec)
        [new_slots, is_single] = split_argument(spec(k), varargin{k}, name);
        slots = [slots, new_slots]; %#ok<AGROW>
        use_single = use_single || is_single;
    end
    if use_single && any(strcmp(ricemath_spectralcore_mex('functions'), [name '_f32']))
        name = [name '_f32'];
    end
    count = max(1, numel(outnames));
    results = cell(1, count);
    [results{:}] = ricemath_spectralcore_mex('call', name, slots{:});
    if isempty(outnames)
        out = results{1};
    else
        out = struct();
        for k = 1:numel(outnames)
            out.(outnames{k}) = results{k};
        end
    end
end

function [slots, is_single] = split_argument(letter, arg, name)
    % Split one argument into real slots.
    is_single = false;
    switch letter
        case 'r'
            slots = {to_real(arg, name)};
        case 'c'
            slots = {to_real(real(arg), name), to_real(imag(arg), name)};
        case 'v'
            fields = {'re', 'im', 'covariance'};
            if ~isstruct(arg) || ~all(isfield(arg, fields))
                error('ricemath:spectralcore:invalid_input', ...
                      '%s: variance must be a struct with re, im, covariance', name);
            end
            slots = cellfun(@(f) to_real(arg.(f), name), fields, 'UniformOutput', false);
        otherwise
            error('ricemath:spectralcore:invalid_input', '%s: bad argument letter', name);
    end
    for k = 1:numel(slots)
        is_single = is_single || isa(slots{k}, 'single');
    end
end

function value = to_real(arg, name)
    % Give a double or single real array.
    if islogical(arg) || (isnumeric(arg) && ~isa(arg, 'single'))
        value = double(arg);
    elseif isa(arg, 'single')
        value = arg;
    else
        error('ricemath:spectralcore:invalid_input', '%s: arguments must be numeric', name);
    end
end
