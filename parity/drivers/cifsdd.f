      PROGRAM CIFSDR
C     Auto-generated bit-exact parity driver for CIFSDD (Rusty Etch).
      INTEGER CMN_CIFS1P(2048)
      COMMON /CIFS1P/ CMN_CIFS1P
      INTEGER CMN_CIFS2P(2048)
      COMMON /CIFS2P/ CMN_CIFS2P
      INTEGER CMN_CIFS3P(2048)
      COMMON /CIFS3P/ CMN_CIFS3P
      INTEGER CMN_CIFS4P(2048)
      COMMON /CIFS4P/ CMN_CIFS4P
      INTEGER CMN_CIFS5P(2048)
      COMMON /CIFS5P/ CMN_CIFS5P
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_CIFS1P(IDX_K) = 0
  101 CONTINUE
      CMN_CIFS1P(1) = 2
      CMN_CIFS1P(2) = 3
      CMN_CIFS1P(3) = 4
      CMN_CIFS1P(4) = 1
      CMN_CIFS1P(5) = 2
      CMN_CIFS1P(6) = 3
      CMN_CIFS1P(7) = 4
      CMN_CIFS1P(8) = 1
      CMN_CIFS1P(9) = 2
      CMN_CIFS1P(10) = 3
      CMN_CIFS1P(11) = 4
      CMN_CIFS1P(12) = 1
      CMN_CIFS1P(13) = 2
      CMN_CIFS1P(14) = 3
      CMN_CIFS1P(15) = 4
      CMN_CIFS1P(16) = 1
      DO 102 IDX_K = 1, 2048
         CMN_CIFS2P(IDX_K) = 0
  102 CONTINUE
      CMN_CIFS2P(1) = 2
      CMN_CIFS2P(2) = 3
      CMN_CIFS2P(3) = 4
      CMN_CIFS2P(4) = 1
      CMN_CIFS2P(5) = 2
      CMN_CIFS2P(6) = 3
      CMN_CIFS2P(7) = 4
      CMN_CIFS2P(8) = 1
      CMN_CIFS2P(9) = 2
      CMN_CIFS2P(10) = 3
      CMN_CIFS2P(11) = 4
      CMN_CIFS2P(12) = 1
      CMN_CIFS2P(13) = 2
      CMN_CIFS2P(14) = 3
      CMN_CIFS2P(15) = 4
      CMN_CIFS2P(16) = 1
      DO 103 IDX_K = 1, 2048
         CMN_CIFS3P(IDX_K) = 0
  103 CONTINUE
      CMN_CIFS3P(1) = 2
      CMN_CIFS3P(2) = 3
      CMN_CIFS3P(3) = 4
      CMN_CIFS3P(4) = 1
      CMN_CIFS3P(5) = 2
      CMN_CIFS3P(6) = 3
      CMN_CIFS3P(7) = 4
      CMN_CIFS3P(8) = 1
      CMN_CIFS3P(9) = 2
      CMN_CIFS3P(10) = 3
      CMN_CIFS3P(11) = 4
      CMN_CIFS3P(12) = 1
      CMN_CIFS3P(13) = 2
      CMN_CIFS3P(14) = 3
      CMN_CIFS3P(15) = 4
      CMN_CIFS3P(16) = 1
      DO 104 IDX_K = 1, 2048
         CMN_CIFS4P(IDX_K) = 0
  104 CONTINUE
      CMN_CIFS4P(1) = 2
      CMN_CIFS4P(2) = 3
      CMN_CIFS4P(3) = 4
      CMN_CIFS4P(4) = 1
      CMN_CIFS4P(5) = 2
      CMN_CIFS4P(6) = 3
      CMN_CIFS4P(7) = 4
      CMN_CIFS4P(8) = 1
      CMN_CIFS4P(9) = 2
      CMN_CIFS4P(10) = 3
      CMN_CIFS4P(11) = 4
      CMN_CIFS4P(12) = 1
      CMN_CIFS4P(13) = 2
      CMN_CIFS4P(14) = 3
      CMN_CIFS4P(15) = 4
      CMN_CIFS4P(16) = 1
      DO 105 IDX_K = 1, 2048
         CMN_CIFS5P(IDX_K) = 0
  105 CONTINUE
      CMN_CIFS5P(1) = 2
      CMN_CIFS5P(2) = 3
      CMN_CIFS5P(3) = 4
      CMN_CIFS5P(4) = 1
      CMN_CIFS5P(5) = 2
      CMN_CIFS5P(6) = 3
      CMN_CIFS5P(7) = 4
      CMN_CIFS5P(8) = 1
      CMN_CIFS5P(9) = 2
      CMN_CIFS5P(10) = 3
      CMN_CIFS5P(11) = 4
      CMN_CIFS5P(12) = 1
      CMN_CIFS5P(13) = 2
      CMN_CIFS5P(14) = 3
      CMN_CIFS5P(15) = 4
      CMN_CIFS5P(16) = 1
      CALL CIFSDD
      WRITE (6, 900) 1
      DO 106 IDX_K = 1, 2048
         IF (CMN_CIFS1P(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CIFS1P', IDX_K, CMN_CIFS1P(IDX_K)
         END IF
  106 CONTINUE
      DO 107 IDX_K = 1, 2048
         IF (CMN_CIFS2P(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CIFS2P', IDX_K, CMN_CIFS2P(IDX_K)
         END IF
  107 CONTINUE
      DO 108 IDX_K = 1, 2048
         IF (CMN_CIFS3P(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CIFS3P', IDX_K, CMN_CIFS3P(IDX_K)
         END IF
  108 CONTINUE
      DO 109 IDX_K = 1, 2048
         IF (CMN_CIFS4P(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CIFS4P', IDX_K, CMN_CIFS4P(IDX_K)
         END IF
  109 CONTINUE
      DO 110 IDX_K = 1, 2048
         IF (CMN_CIFS5P(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CIFS5P', IDX_K, CMN_CIFS5P(IDX_K)
         END IF
  110 CONTINUE
C     ---- CASE 2 ----
      DO 111 IDX_K = 1, 2048
         CMN_CIFS1P(IDX_K) = 0
  111 CONTINUE
      CMN_CIFS1P(1) = 1
      CMN_CIFS1P(2) = 2
      CMN_CIFS1P(3) = 3
      CMN_CIFS1P(4) = 4
      CMN_CIFS1P(5) = 1
      CMN_CIFS1P(6) = 2
      CMN_CIFS1P(7) = 3
      CMN_CIFS1P(8) = 4
      CMN_CIFS1P(9) = 1
      CMN_CIFS1P(10) = 2
      CMN_CIFS1P(11) = 3
      CMN_CIFS1P(12) = 4
      CMN_CIFS1P(13) = 1
      CMN_CIFS1P(14) = 2
      CMN_CIFS1P(15) = 3
      CMN_CIFS1P(16) = 4
      DO 112 IDX_K = 1, 2048
         CMN_CIFS2P(IDX_K) = 0
  112 CONTINUE
      CMN_CIFS2P(1) = 1
      CMN_CIFS2P(2) = 2
      CMN_CIFS2P(3) = 3
      CMN_CIFS2P(4) = 4
      CMN_CIFS2P(5) = 1
      CMN_CIFS2P(6) = 2
      CMN_CIFS2P(7) = 3
      CMN_CIFS2P(8) = 4
      CMN_CIFS2P(9) = 1
      CMN_CIFS2P(10) = 2
      CMN_CIFS2P(11) = 3
      CMN_CIFS2P(12) = 4
      CMN_CIFS2P(13) = 1
      CMN_CIFS2P(14) = 2
      CMN_CIFS2P(15) = 3
      CMN_CIFS2P(16) = 4
      DO 113 IDX_K = 1, 2048
         CMN_CIFS3P(IDX_K) = 0
  113 CONTINUE
      CMN_CIFS3P(1) = 1
      CMN_CIFS3P(2) = 2
      CMN_CIFS3P(3) = 3
      CMN_CIFS3P(4) = 4
      CMN_CIFS3P(5) = 1
      CMN_CIFS3P(6) = 2
      CMN_CIFS3P(7) = 3
      CMN_CIFS3P(8) = 4
      CMN_CIFS3P(9) = 1
      CMN_CIFS3P(10) = 2
      CMN_CIFS3P(11) = 3
      CMN_CIFS3P(12) = 4
      CMN_CIFS3P(13) = 1
      CMN_CIFS3P(14) = 2
      CMN_CIFS3P(15) = 3
      CMN_CIFS3P(16) = 4
      DO 114 IDX_K = 1, 2048
         CMN_CIFS4P(IDX_K) = 0
  114 CONTINUE
      CMN_CIFS4P(1) = 1
      CMN_CIFS4P(2) = 2
      CMN_CIFS4P(3) = 3
      CMN_CIFS4P(4) = 4
      CMN_CIFS4P(5) = 1
      CMN_CIFS4P(6) = 2
      CMN_CIFS4P(7) = 3
      CMN_CIFS4P(8) = 4
      CMN_CIFS4P(9) = 1
      CMN_CIFS4P(10) = 2
      CMN_CIFS4P(11) = 3
      CMN_CIFS4P(12) = 4
      CMN_CIFS4P(13) = 1
      CMN_CIFS4P(14) = 2
      CMN_CIFS4P(15) = 3
      CMN_CIFS4P(16) = 4
      DO 115 IDX_K = 1, 2048
         CMN_CIFS5P(IDX_K) = 0
  115 CONTINUE
      CMN_CIFS5P(1) = 1
      CMN_CIFS5P(2) = 2
      CMN_CIFS5P(3) = 3
      CMN_CIFS5P(4) = 4
      CMN_CIFS5P(5) = 1
      CMN_CIFS5P(6) = 2
      CMN_CIFS5P(7) = 3
      CMN_CIFS5P(8) = 4
      CMN_CIFS5P(9) = 1
      CMN_CIFS5P(10) = 2
      CMN_CIFS5P(11) = 3
      CMN_CIFS5P(12) = 4
      CMN_CIFS5P(13) = 1
      CMN_CIFS5P(14) = 2
      CMN_CIFS5P(15) = 3
      CMN_CIFS5P(16) = 4
      CALL CIFSDD
      WRITE (6, 900) 2
      DO 116 IDX_K = 1, 2048
         IF (CMN_CIFS1P(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CIFS1P', IDX_K, CMN_CIFS1P(IDX_K)
         END IF
  116 CONTINUE
      DO 117 IDX_K = 1, 2048
         IF (CMN_CIFS2P(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CIFS2P', IDX_K, CMN_CIFS2P(IDX_K)
         END IF
  117 CONTINUE
      DO 118 IDX_K = 1, 2048
         IF (CMN_CIFS3P(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CIFS3P', IDX_K, CMN_CIFS3P(IDX_K)
         END IF
  118 CONTINUE
      DO 119 IDX_K = 1, 2048
         IF (CMN_CIFS4P(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CIFS4P', IDX_K, CMN_CIFS4P(IDX_K)
         END IF
  119 CONTINUE
      DO 120 IDX_K = 1, 2048
         IF (CMN_CIFS5P(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CIFS5P', IDX_K, CMN_CIFS5P(IDX_K)
         END IF
  120 CONTINUE
C     ---- CASE 3 ----
      DO 121 IDX_K = 1, 2048
         CMN_CIFS1P(IDX_K) = 0
  121 CONTINUE
      CMN_CIFS1P(1) = 4
      CMN_CIFS1P(2) = 1
      CMN_CIFS1P(3) = 2
      CMN_CIFS1P(4) = 3
      CMN_CIFS1P(5) = 4
      CMN_CIFS1P(6) = 1
      CMN_CIFS1P(7) = 2
      CMN_CIFS1P(8) = 3
      CMN_CIFS1P(9) = 4
      CMN_CIFS1P(10) = 1
      CMN_CIFS1P(11) = 2
      CMN_CIFS1P(12) = 3
      CMN_CIFS1P(13) = 4
      CMN_CIFS1P(14) = 1
      CMN_CIFS1P(15) = 2
      CMN_CIFS1P(16) = 3
      DO 122 IDX_K = 1, 2048
         CMN_CIFS2P(IDX_K) = 0
  122 CONTINUE
      CMN_CIFS2P(1) = 4
      CMN_CIFS2P(2) = 1
      CMN_CIFS2P(3) = 2
      CMN_CIFS2P(4) = 3
      CMN_CIFS2P(5) = 4
      CMN_CIFS2P(6) = 1
      CMN_CIFS2P(7) = 2
      CMN_CIFS2P(8) = 3
      CMN_CIFS2P(9) = 4
      CMN_CIFS2P(10) = 1
      CMN_CIFS2P(11) = 2
      CMN_CIFS2P(12) = 3
      CMN_CIFS2P(13) = 4
      CMN_CIFS2P(14) = 1
      CMN_CIFS2P(15) = 2
      CMN_CIFS2P(16) = 3
      DO 123 IDX_K = 1, 2048
         CMN_CIFS3P(IDX_K) = 0
  123 CONTINUE
      CMN_CIFS3P(1) = 4
      CMN_CIFS3P(2) = 1
      CMN_CIFS3P(3) = 2
      CMN_CIFS3P(4) = 3
      CMN_CIFS3P(5) = 4
      CMN_CIFS3P(6) = 1
      CMN_CIFS3P(7) = 2
      CMN_CIFS3P(8) = 3
      CMN_CIFS3P(9) = 4
      CMN_CIFS3P(10) = 1
      CMN_CIFS3P(11) = 2
      CMN_CIFS3P(12) = 3
      CMN_CIFS3P(13) = 4
      CMN_CIFS3P(14) = 1
      CMN_CIFS3P(15) = 2
      CMN_CIFS3P(16) = 3
      DO 124 IDX_K = 1, 2048
         CMN_CIFS4P(IDX_K) = 0
  124 CONTINUE
      CMN_CIFS4P(1) = 4
      CMN_CIFS4P(2) = 1
      CMN_CIFS4P(3) = 2
      CMN_CIFS4P(4) = 3
      CMN_CIFS4P(5) = 4
      CMN_CIFS4P(6) = 1
      CMN_CIFS4P(7) = 2
      CMN_CIFS4P(8) = 3
      CMN_CIFS4P(9) = 4
      CMN_CIFS4P(10) = 1
      CMN_CIFS4P(11) = 2
      CMN_CIFS4P(12) = 3
      CMN_CIFS4P(13) = 4
      CMN_CIFS4P(14) = 1
      CMN_CIFS4P(15) = 2
      CMN_CIFS4P(16) = 3
      DO 125 IDX_K = 1, 2048
         CMN_CIFS5P(IDX_K) = 0
  125 CONTINUE
      CMN_CIFS5P(1) = 4
      CMN_CIFS5P(2) = 1
      CMN_CIFS5P(3) = 2
      CMN_CIFS5P(4) = 3
      CMN_CIFS5P(5) = 4
      CMN_CIFS5P(6) = 1
      CMN_CIFS5P(7) = 2
      CMN_CIFS5P(8) = 3
      CMN_CIFS5P(9) = 4
      CMN_CIFS5P(10) = 1
      CMN_CIFS5P(11) = 2
      CMN_CIFS5P(12) = 3
      CMN_CIFS5P(13) = 4
      CMN_CIFS5P(14) = 1
      CMN_CIFS5P(15) = 2
      CMN_CIFS5P(16) = 3
      CALL CIFSDD
      WRITE (6, 900) 3
      DO 126 IDX_K = 1, 2048
         IF (CMN_CIFS1P(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CIFS1P', IDX_K, CMN_CIFS1P(IDX_K)
         END IF
  126 CONTINUE
      DO 127 IDX_K = 1, 2048
         IF (CMN_CIFS2P(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CIFS2P', IDX_K, CMN_CIFS2P(IDX_K)
         END IF
  127 CONTINUE
      DO 128 IDX_K = 1, 2048
         IF (CMN_CIFS3P(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CIFS3P', IDX_K, CMN_CIFS3P(IDX_K)
         END IF
  128 CONTINUE
      DO 129 IDX_K = 1, 2048
         IF (CMN_CIFS4P(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CIFS4P', IDX_K, CMN_CIFS4P(IDX_K)
         END IF
  129 CONTINUE
      DO 130 IDX_K = 1, 2048
         IF (CMN_CIFS5P(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CIFS5P', IDX_K, CMN_CIFS5P(IDX_K)
         END IF
  130 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
