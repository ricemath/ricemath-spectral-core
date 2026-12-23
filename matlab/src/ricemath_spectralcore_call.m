function [out, err] = ricemath_spectralcore_call(name, outnames, spec, varargin)
    % RICEMATH_SPECTRALCORE_CALL  Call one C function of the library through the MEX gateway.
    %
    %   out = ricemath_spectralcore_call(name, outnames, spec, arg1, ...)
    %   [out, err] = ricemath_spectralcore_call(name, outnames, spec, arg1, ...)
    %
    %   name: Rust name of the function; a single input selects the _f32 export when it exists.
    %   outnames: cell of the C field names of a struct result, or {} for a plain array.
    %   spec: one letter for each argument: r real array, c complex array, v variance struct.
    %   With one output a C status throws ricemath:spectralcore:<kind name>. With two outputs it
    %   never throws for a C status: out is [] and err is a struct with status, kind_name,
    %   message and the set fields of the detail (argument, reason); on success err is [].
    %   The function does no numeric work: it splits arguments into real slots for the gateway.
    %
    % Copyright (c) 2026 Kevin J. Rice
    err = [];
    if nargout < 2
        out = dispatch(name, outnames, spec, varargin);
        return
    end
    try
        out = dispatch(name, outnames, spec, varargin);
    catch caught
        prefix = 'ricemath:spectralcore:';
        if ~strncmp(caught.identifier, prefix, numel(prefix))
            rethrow(caught);
        end
        out = [];
        err = error_struct(caught.identifier(numel(prefix) + 1:end), caught.message);
    end
end

function err = error_struct(kind_name, message)
    % Build the error struct from the kind name and the text of the C library.
    kinds = {'ok', 'invalid_input', 'length', 'overflow', 'null_pointer', 'internal'};
    status = find(strcmp(kinds, kind_name)) - 1;
    if isempty(status)
        status = 5;
    end
    % The gateway puts its own name before the detail text; the detail starts after it.
    detail = regexprep(message, '^ricemath_spectralcore_mex: ', '');
    err = struct('status', status, 'kind_name', kind_name, 'message', detail);
    cut = strfind(detail, ': ');
    if ~isempty(cut)
        err.argument = detail(1:cut(1) - 1);
        err.reason = detail(cut(1) + 2:end);
    end
end

function out = dispatch(name, outnames, spec, varargin_in)
    % Run the call with the argument cell of the caller.
    varargin = varargin_in;
    if ischar(outnames)
        out = call_buffer(name, outnames, spec, varargin);
        return
    end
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

function out = call_buffer(name, outspec, spec, args)
    % Call a function with slice arguments: the gateway takes real column vectors.
    if numel(spec) ~= numel(args)
        error('ricemath:spectralcore:invalid_input', '%s: wrong number of arguments', name);
    end
    slots = cell(1, numel(args));
    for k = 1:numel(args)
        arg = args{k};
        if ~isnumeric(arg) && ~islogical(arg)
            error('ricemath:spectralcore:invalid_input', '%s: arguments must be numeric', name);
        end
        if any(spec(k) == 'dzi')
            slots{k} = double(arg);
        elseif spec(k) == 'C'
            arg = double(arg(:));
            slots{k} = reshape([real(arg).'; imag(arg).'], [], 1);
        else
            slots{k} = double(arg(:));
        end
    end
    parts = strsplit(outspec, ',');
    results = cell(1, numel(parts));
    [results{:}] = ricemath_spectralcore_mex('buffer', name, slots{:});
    out = struct();
    for k = 1:numel(parts)
        field = strsplit(parts{k}, ':');
        v = results{k};
        switch field{2}
            case 'c'
                v = complex(v(1:2:end), v(2:2:end));
            case 'v'
                v = struct('re', v(1:3:end), 'im', v(2:3:end), 'covariance', v(3:3:end));
            case 'n'
                v = v(1);
        end
        out.(field{1}) = v;
    end
    if numel(parts) == 1
        out = out.(field{1});
    end
end
