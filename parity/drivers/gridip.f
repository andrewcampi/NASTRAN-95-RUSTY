      PROGRAM GRIDDR
C     Auto-generated bit-exact parity driver for GRIDIP (Rusty Etch).
      INTEGER CMN_CMBFND(2048)
      COMMON /CMBFND/ CMN_CMBFND
      INTEGER A_GRID
      INTEGER A_SEQSS
      INTEGER A_LEN
      INTEGER A_IPSET(2048)
      INTEGER A_CSET(2048)
      INTEGER A_NO
      INTEGER A_Z(2048)
      INTEGER A_LLOC
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_CMBFND(IDX_K) = 1
  101 CONTINUE
      CMN_CMBFND(1) = 2
      CMN_CMBFND(2) = 3
      CMN_CMBFND(3) = 4
      CMN_CMBFND(4) = 1
      CMN_CMBFND(5) = 2
      CMN_CMBFND(6) = 3
      CMN_CMBFND(7) = 4
      CMN_CMBFND(8) = 1
      CMN_CMBFND(9) = 2
      CMN_CMBFND(10) = 3
      CMN_CMBFND(11) = 4
      CMN_CMBFND(12) = 1
      CMN_CMBFND(13) = 2
      CMN_CMBFND(14) = 3
      CMN_CMBFND(15) = 4
      CMN_CMBFND(16) = 1
      A_GRID = 1
      A_SEQSS = 1
      A_LEN = 4
      DO 102 IDX_K = 1, 2048
         A_IPSET(IDX_K) = 1
  102 CONTINUE
      A_IPSET(1) = 1
      A_IPSET(2) = 2
      A_IPSET(3) = 3
      A_IPSET(4) = 4
      A_IPSET(5) = 1
      A_IPSET(6) = 2
      A_IPSET(7) = 3
      A_IPSET(8) = 4
      A_IPSET(9) = 1
      A_IPSET(10) = 2
      A_IPSET(11) = 3
      A_IPSET(12) = 4
      A_IPSET(13) = 1
      A_IPSET(14) = 2
      A_IPSET(15) = 3
      A_IPSET(16) = 4
      A_IPSET(17) = 1
      A_IPSET(18) = 2
      A_IPSET(19) = 3
      A_IPSET(20) = 4
      A_IPSET(21) = 1
      A_IPSET(22) = 2
      A_IPSET(23) = 3
      A_IPSET(24) = 4
      A_IPSET(25) = 1
      A_IPSET(26) = 2
      A_IPSET(27) = 3
      A_IPSET(28) = 4
      A_IPSET(29) = 1
      A_IPSET(30) = 2
      A_IPSET(31) = 3
      A_IPSET(32) = 4
      DO 103 IDX_K = 1, 2048
         A_CSET(IDX_K) = 1
  103 CONTINUE
      A_CSET(1) = 1
      A_CSET(2) = 2
      A_CSET(3) = 3
      A_CSET(4) = 4
      A_CSET(5) = 1
      A_CSET(6) = 2
      A_CSET(7) = 3
      A_CSET(8) = 4
      A_CSET(9) = 1
      A_CSET(10) = 2
      A_CSET(11) = 3
      A_CSET(12) = 4
      A_CSET(13) = 1
      A_CSET(14) = 2
      A_CSET(15) = 3
      A_CSET(16) = 4
      A_CSET(17) = 1
      A_CSET(18) = 2
      A_CSET(19) = 3
      A_CSET(20) = 4
      A_CSET(21) = 1
      A_CSET(22) = 2
      A_CSET(23) = 3
      A_CSET(24) = 4
      A_CSET(25) = 1
      A_CSET(26) = 2
      A_CSET(27) = 3
      A_CSET(28) = 4
      A_CSET(29) = 1
      A_CSET(30) = 2
      A_CSET(31) = 3
      A_CSET(32) = 4
      A_NO = 4
      DO 104 IDX_K = 1, 2048
         A_Z(IDX_K) = 1
  104 CONTINUE
      A_Z(1) = 1
      A_Z(2) = 2
      A_Z(3) = 3
      A_Z(4) = 4
      A_Z(5) = 1
      A_Z(6) = 2
      A_Z(7) = 3
      A_Z(8) = 4
      A_Z(9) = 1
      A_Z(10) = 2
      A_Z(11) = 3
      A_Z(12) = 4
      A_Z(13) = 1
      A_Z(14) = 2
      A_Z(15) = 3
      A_Z(16) = 4
      A_Z(17) = 1
      A_Z(18) = 2
      A_Z(19) = 3
      A_Z(20) = 4
      A_Z(21) = 1
      A_Z(22) = 2
      A_Z(23) = 3
      A_Z(24) = 4
      A_Z(25) = 1
      A_Z(26) = 2
      A_Z(27) = 3
      A_Z(28) = 4
      A_Z(29) = 1
      A_Z(30) = 2
      A_Z(31) = 3
      A_Z(32) = 4
      A_LLOC = 4
      CALL GRIDIP(A_GRID, A_SEQSS, A_LEN, A_IPSET, A_CSET, A_NO, A_Z, A_LLOC)
      WRITE (6, 900) 1
      WRITE (6, 908) 'GRID', 1, A_GRID
      DO 105 IDX_K = 1, 2048
         IF (A_IPSET(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'IPSET', IDX_K, A_IPSET(IDX_K)
         END IF
  105 CONTINUE
      DO 106 IDX_K = 1, 2048
         IF (A_CSET(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CSET', IDX_K, A_CSET(IDX_K)
         END IF
  106 CONTINUE
      WRITE (6, 908) 'NO', 1, A_NO
      DO 107 IDX_K = 1, 2048
         IF (A_Z(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'Z', IDX_K, A_Z(IDX_K)
         END IF
  107 CONTINUE
      WRITE (6, 908) 'LLOC', 1, A_LLOC
      DO 108 IDX_K = 1, 2048
         IF (CMN_CMBFND(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CMBFND', IDX_K, CMN_CMBFND(IDX_K)
         END IF
  108 CONTINUE
C     ---- CASE 2 ----
      DO 109 IDX_K = 1, 2048
         CMN_CMBFND(IDX_K) = 1
  109 CONTINUE
      CMN_CMBFND(1) = 1
      CMN_CMBFND(2) = 2
      CMN_CMBFND(3) = 3
      CMN_CMBFND(4) = 4
      CMN_CMBFND(5) = 1
      CMN_CMBFND(6) = 2
      CMN_CMBFND(7) = 3
      CMN_CMBFND(8) = 4
      CMN_CMBFND(9) = 1
      CMN_CMBFND(10) = 2
      CMN_CMBFND(11) = 3
      CMN_CMBFND(12) = 4
      CMN_CMBFND(13) = 1
      CMN_CMBFND(14) = 2
      CMN_CMBFND(15) = 3
      CMN_CMBFND(16) = 4
      A_GRID = 4
      A_SEQSS = 1
      A_LEN = 3
      DO 110 IDX_K = 1, 2048
         A_IPSET(IDX_K) = 1
  110 CONTINUE
      A_IPSET(1) = 4
      A_IPSET(2) = 1
      A_IPSET(3) = 2
      A_IPSET(4) = 3
      A_IPSET(5) = 4
      A_IPSET(6) = 1
      A_IPSET(7) = 2
      A_IPSET(8) = 3
      A_IPSET(9) = 4
      A_IPSET(10) = 1
      A_IPSET(11) = 2
      A_IPSET(12) = 3
      A_IPSET(13) = 4
      A_IPSET(14) = 1
      A_IPSET(15) = 2
      A_IPSET(16) = 3
      A_IPSET(17) = 4
      A_IPSET(18) = 1
      A_IPSET(19) = 2
      A_IPSET(20) = 3
      A_IPSET(21) = 4
      A_IPSET(22) = 1
      A_IPSET(23) = 2
      A_IPSET(24) = 3
      A_IPSET(25) = 4
      A_IPSET(26) = 1
      A_IPSET(27) = 2
      A_IPSET(28) = 3
      A_IPSET(29) = 4
      A_IPSET(30) = 1
      A_IPSET(31) = 2
      A_IPSET(32) = 3
      DO 111 IDX_K = 1, 2048
         A_CSET(IDX_K) = 1
  111 CONTINUE
      A_CSET(1) = 4
      A_CSET(2) = 1
      A_CSET(3) = 2
      A_CSET(4) = 3
      A_CSET(5) = 4
      A_CSET(6) = 1
      A_CSET(7) = 2
      A_CSET(8) = 3
      A_CSET(9) = 4
      A_CSET(10) = 1
      A_CSET(11) = 2
      A_CSET(12) = 3
      A_CSET(13) = 4
      A_CSET(14) = 1
      A_CSET(15) = 2
      A_CSET(16) = 3
      A_CSET(17) = 4
      A_CSET(18) = 1
      A_CSET(19) = 2
      A_CSET(20) = 3
      A_CSET(21) = 4
      A_CSET(22) = 1
      A_CSET(23) = 2
      A_CSET(24) = 3
      A_CSET(25) = 4
      A_CSET(26) = 1
      A_CSET(27) = 2
      A_CSET(28) = 3
      A_CSET(29) = 4
      A_CSET(30) = 1
      A_CSET(31) = 2
      A_CSET(32) = 3
      A_NO = 1
      DO 112 IDX_K = 1, 2048
         A_Z(IDX_K) = 1
  112 CONTINUE
      A_Z(1) = 4
      A_Z(2) = 1
      A_Z(3) = 2
      A_Z(4) = 3
      A_Z(5) = 4
      A_Z(6) = 1
      A_Z(7) = 2
      A_Z(8) = 3
      A_Z(9) = 4
      A_Z(10) = 1
      A_Z(11) = 2
      A_Z(12) = 3
      A_Z(13) = 4
      A_Z(14) = 1
      A_Z(15) = 2
      A_Z(16) = 3
      A_Z(17) = 4
      A_Z(18) = 1
      A_Z(19) = 2
      A_Z(20) = 3
      A_Z(21) = 4
      A_Z(22) = 1
      A_Z(23) = 2
      A_Z(24) = 3
      A_Z(25) = 4
      A_Z(26) = 1
      A_Z(27) = 2
      A_Z(28) = 3
      A_Z(29) = 4
      A_Z(30) = 1
      A_Z(31) = 2
      A_Z(32) = 3
      A_LLOC = 1
      CALL GRIDIP(A_GRID, A_SEQSS, A_LEN, A_IPSET, A_CSET, A_NO, A_Z, A_LLOC)
      WRITE (6, 900) 2
      WRITE (6, 908) 'GRID', 1, A_GRID
      DO 113 IDX_K = 1, 2048
         IF (A_IPSET(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'IPSET', IDX_K, A_IPSET(IDX_K)
         END IF
  113 CONTINUE
      DO 114 IDX_K = 1, 2048
         IF (A_CSET(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CSET', IDX_K, A_CSET(IDX_K)
         END IF
  114 CONTINUE
      WRITE (6, 908) 'NO', 1, A_NO
      DO 115 IDX_K = 1, 2048
         IF (A_Z(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'Z', IDX_K, A_Z(IDX_K)
         END IF
  115 CONTINUE
      WRITE (6, 908) 'LLOC', 1, A_LLOC
      DO 116 IDX_K = 1, 2048
         IF (CMN_CMBFND(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CMBFND', IDX_K, CMN_CMBFND(IDX_K)
         END IF
  116 CONTINUE
C     ---- CASE 3 ----
      DO 117 IDX_K = 1, 2048
         CMN_CMBFND(IDX_K) = 1
  117 CONTINUE
      CMN_CMBFND(1) = 4
      CMN_CMBFND(2) = 1
      CMN_CMBFND(3) = 2
      CMN_CMBFND(4) = 3
      CMN_CMBFND(5) = 4
      CMN_CMBFND(6) = 1
      CMN_CMBFND(7) = 2
      CMN_CMBFND(8) = 3
      CMN_CMBFND(9) = 4
      CMN_CMBFND(10) = 1
      CMN_CMBFND(11) = 2
      CMN_CMBFND(12) = 3
      CMN_CMBFND(13) = 4
      CMN_CMBFND(14) = 1
      CMN_CMBFND(15) = 2
      CMN_CMBFND(16) = 3
      A_GRID = 6
      A_SEQSS = 2
      A_LEN = 6
      DO 118 IDX_K = 1, 2048
         A_IPSET(IDX_K) = 1
  118 CONTINUE
      A_IPSET(1) = 3
      A_IPSET(2) = 4
      A_IPSET(3) = 1
      A_IPSET(4) = 2
      A_IPSET(5) = 3
      A_IPSET(6) = 4
      A_IPSET(7) = 1
      A_IPSET(8) = 2
      A_IPSET(9) = 3
      A_IPSET(10) = 4
      A_IPSET(11) = 1
      A_IPSET(12) = 2
      A_IPSET(13) = 3
      A_IPSET(14) = 4
      A_IPSET(15) = 1
      A_IPSET(16) = 2
      A_IPSET(17) = 3
      A_IPSET(18) = 4
      A_IPSET(19) = 1
      A_IPSET(20) = 2
      A_IPSET(21) = 3
      A_IPSET(22) = 4
      A_IPSET(23) = 1
      A_IPSET(24) = 2
      A_IPSET(25) = 3
      A_IPSET(26) = 4
      A_IPSET(27) = 1
      A_IPSET(28) = 2
      A_IPSET(29) = 3
      A_IPSET(30) = 4
      A_IPSET(31) = 1
      A_IPSET(32) = 2
      DO 119 IDX_K = 1, 2048
         A_CSET(IDX_K) = 1
  119 CONTINUE
      A_CSET(1) = 3
      A_CSET(2) = 4
      A_CSET(3) = 1
      A_CSET(4) = 2
      A_CSET(5) = 3
      A_CSET(6) = 4
      A_CSET(7) = 1
      A_CSET(8) = 2
      A_CSET(9) = 3
      A_CSET(10) = 4
      A_CSET(11) = 1
      A_CSET(12) = 2
      A_CSET(13) = 3
      A_CSET(14) = 4
      A_CSET(15) = 1
      A_CSET(16) = 2
      A_CSET(17) = 3
      A_CSET(18) = 4
      A_CSET(19) = 1
      A_CSET(20) = 2
      A_CSET(21) = 3
      A_CSET(22) = 4
      A_CSET(23) = 1
      A_CSET(24) = 2
      A_CSET(25) = 3
      A_CSET(26) = 4
      A_CSET(27) = 1
      A_CSET(28) = 2
      A_CSET(29) = 3
      A_CSET(30) = 4
      A_CSET(31) = 1
      A_CSET(32) = 2
      A_NO = 2
      DO 120 IDX_K = 1, 2048
         A_Z(IDX_K) = 1
  120 CONTINUE
      A_Z(1) = 3
      A_Z(2) = 4
      A_Z(3) = 1
      A_Z(4) = 2
      A_Z(5) = 3
      A_Z(6) = 4
      A_Z(7) = 1
      A_Z(8) = 2
      A_Z(9) = 3
      A_Z(10) = 4
      A_Z(11) = 1
      A_Z(12) = 2
      A_Z(13) = 3
      A_Z(14) = 4
      A_Z(15) = 1
      A_Z(16) = 2
      A_Z(17) = 3
      A_Z(18) = 4
      A_Z(19) = 1
      A_Z(20) = 2
      A_Z(21) = 3
      A_Z(22) = 4
      A_Z(23) = 1
      A_Z(24) = 2
      A_Z(25) = 3
      A_Z(26) = 4
      A_Z(27) = 1
      A_Z(28) = 2
      A_Z(29) = 3
      A_Z(30) = 4
      A_Z(31) = 1
      A_Z(32) = 2
      A_LLOC = 3
      CALL GRIDIP(A_GRID, A_SEQSS, A_LEN, A_IPSET, A_CSET, A_NO, A_Z, A_LLOC)
      WRITE (6, 900) 3
      WRITE (6, 908) 'GRID', 1, A_GRID
      DO 121 IDX_K = 1, 2048
         IF (A_IPSET(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'IPSET', IDX_K, A_IPSET(IDX_K)
         END IF
  121 CONTINUE
      DO 122 IDX_K = 1, 2048
         IF (A_CSET(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CSET', IDX_K, A_CSET(IDX_K)
         END IF
  122 CONTINUE
      WRITE (6, 908) 'NO', 1, A_NO
      DO 123 IDX_K = 1, 2048
         IF (A_Z(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'Z', IDX_K, A_Z(IDX_K)
         END IF
  123 CONTINUE
      WRITE (6, 908) 'LLOC', 1, A_LLOC
      DO 124 IDX_K = 1, 2048
         IF (CMN_CMBFND(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CMBFND', IDX_K, CMN_CMBFND(IDX_K)
         END IF
  124 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
