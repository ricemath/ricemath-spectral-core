identification division.
program-id. spectrum.
data division.
working-storage section.
copy "rm-constants.cpy".
copy "rm-arguments.cpy".
copy "rm-detail.cpy" replacing ==rm-detail== by ==error-detail==
    ==rm-kind== by ==error-kind==.
01 samples.
   02 sample occurs 4.
      03 sample-re comp-2.
      03 sample-im comp-2.
01 spectrum-values.
   02 bin occurs 4.
      03 bin-re comp-2.
      03 bin-im comp-2.
01 workspace.
   02 work-value occurs 128.
      03 work-re comp-2.
      03 work-im comp-2.
01 i binary-long.
01 shown-re pic -(4)9.999.
01 shown-im pic -(4)9.999.
procedure division.
    initialize samples spectrum-values
    perform varying i from 1 by 1 until i > 4
        move i to sample-re(i)
    end-perform
    set rm-x to address of samples
    set rm-out to address of spectrum-values
    set rm-scratch to address of workspace
    set rm-detail to address of error-detail
    move 4 to rm-n rm-x-len rm-out-len
    move 128 to rm-scratch-len
    move rm-forward to rm-direction
    move rm-norm-backward to rm-norm
    perform rm-fft-scratch-len
    if rm-size-result > rm-scratch-len
        display "Scratch buffer is too small"
        move 1 to return-code
        goback
    end-if
    perform rm-fft
    if rm-status not = rm-ok
        display "Error: " rm-status " " rm-argument " " rm-reason
        move 1 to return-code
        goback
    end-if
    perform varying i from 1 by 1 until i > 4
        move bin-re(i) to shown-re
        move bin-im(i) to shown-im
        display function trim(shown-re) " " function trim(shown-im)
    end-perform
    move 0 to return-code
    goback.
copy "rm-calls.cpy".
