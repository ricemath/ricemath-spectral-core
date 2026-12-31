*> From capi/include/ricemath_spectral_core.h. See cobol/generate.py.
*> Pointer fields must address caller-owned buffers.
*> size_t has 8 bytes on this target.
01 rm-status usage binary-long signed.
01 rm-size-result usage binary-double unsigned.
01 rm-x usage pointer.
01 rm-x-len usage binary-double unsigned.
01 rm-direction usage binary-long signed.
01 rm-norm usage binary-long signed.
01 rm-out usage pointer.
01 rm-out-len usage binary-double unsigned.
01 rm-detail usage pointer.
01 rm-std-dev usage pointer.
01 rm-std-dev-len usage binary-double unsigned.
01 rm-variance usage pointer.
01 rm-variance-len usage binary-double unsigned.
01 rm-scratch usage pointer.
01 rm-scratch-len usage binary-double unsigned.
01 rm-out-std-dev usage pointer.
01 rm-out-std-dev-len usage binary-double unsigned.
01 rm-kind usage binary-long signed.
01 rm-shape usage pointer.
01 rm-ndim usage binary-double unsigned.
01 rm-axes usage pointer.
01 rm-axes-len usage binary-double unsigned.
01 rm-window usage pointer.
01 rm-window-len usage binary-double unsigned.
01 rm-order usage binary-long signed.
01 rm-spacing usage comp-2.
01 rm-spacing32 usage comp-1.
01 rm-n usage binary-double unsigned.
01 rm-kinds usage pointer.
01 rm-kinds-len usage binary-double unsigned.
01 rm-offsets usage pointer.
01 rm-offsets-len usage binary-double unsigned.
01 rm-work usage pointer.
01 rm-work-len usage binary-double unsigned.
