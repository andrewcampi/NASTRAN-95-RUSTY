      PROGRAM DSMSDR
C     Auto-generated bit-exact parity driver for DSMSG1 (Rusty Etch).
      INTEGER CMN_PACKX(2048)
      COMMON /PACKX/ CMN_PACKX
      INTEGER CMN_SYSTEM(2048)
      COMMON /SYSTEM/ CMN_SYSTEM
      INTEGER CMN_UNPAKX(2048)
      COMMON /UNPAKX/ CMN_UNPAKX
      INTEGER CMN_ZBLPKX(2048)
      COMMON /ZBLPKX/ CMN_ZBLPKX
      INTEGER CMN_ZNTPKX(2048)
      COMMON /ZNTPKX/ CMN_ZNTPKX
      INTEGER A_BLOCK(2048)
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_PACKX(IDX_K) = 0
  101 CONTINUE
      CMN_PACKX(1) = 2
      CMN_PACKX(2) = 3
      CMN_PACKX(3) = 4
      CMN_PACKX(4) = 1
      CMN_PACKX(5) = 2
      CMN_PACKX(6) = 3
      CMN_PACKX(7) = 4
      CMN_PACKX(8) = 1
      CMN_PACKX(9) = 2
      CMN_PACKX(10) = 3
      CMN_PACKX(11) = 4
      CMN_PACKX(12) = 1
      CMN_PACKX(13) = 2
      CMN_PACKX(14) = 3
      CMN_PACKX(15) = 4
      CMN_PACKX(16) = 1
      DO 102 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  102 CONTINUE
      CMN_SYSTEM(2) = 6
      CMN_SYSTEM(46) = 30030011
      CMN_SYSTEM(47) = 40060022
      CMN_SYSTEM(48) = 50090030
      CMN_SYSTEM(49) = 20120041
      CMN_SYSTEM(50) = 30150002
      CMN_SYSTEM(51) = 40180010
      CMN_SYSTEM(52) = 50210021
      CMN_SYSTEM(53) = 20240032
      CMN_SYSTEM(54) = 30270040
      DO 103 IDX_K = 1, 2048
         CMN_UNPAKX(IDX_K) = 0
  103 CONTINUE
      CMN_UNPAKX(1) = 2
      CMN_UNPAKX(2) = 3
      CMN_UNPAKX(3) = 4
      CMN_UNPAKX(4) = 1
      CMN_UNPAKX(5) = 2
      CMN_UNPAKX(6) = 3
      CMN_UNPAKX(7) = 4
      CMN_UNPAKX(8) = 1
      CMN_UNPAKX(9) = 2
      CMN_UNPAKX(10) = 3
      CMN_UNPAKX(11) = 4
      CMN_UNPAKX(12) = 1
      CMN_UNPAKX(13) = 2
      CMN_UNPAKX(14) = 3
      CMN_UNPAKX(15) = 4
      CMN_UNPAKX(16) = 1
      DO 104 IDX_K = 1, 2048
         CMN_ZBLPKX(IDX_K) = 0
  104 CONTINUE
      CMN_ZBLPKX(1) = 2
      CMN_ZBLPKX(2) = 3
      CMN_ZBLPKX(3) = 4
      CMN_ZBLPKX(4) = 1
      CMN_ZBLPKX(5) = 2
      CMN_ZBLPKX(6) = 3
      CMN_ZBLPKX(7) = 4
      CMN_ZBLPKX(8) = 1
      CMN_ZBLPKX(9) = 2
      CMN_ZBLPKX(10) = 3
      CMN_ZBLPKX(11) = 4
      CMN_ZBLPKX(12) = 1
      CMN_ZBLPKX(13) = 2
      CMN_ZBLPKX(14) = 3
      CMN_ZBLPKX(15) = 4
      CMN_ZBLPKX(16) = 1
      DO 105 IDX_K = 1, 2048
         CMN_ZNTPKX(IDX_K) = 0
  105 CONTINUE
      CMN_ZNTPKX(1) = 2
      CMN_ZNTPKX(2) = 3
      CMN_ZNTPKX(3) = 4
      CMN_ZNTPKX(4) = 1
      CMN_ZNTPKX(5) = 2
      CMN_ZNTPKX(6) = 3
      CMN_ZNTPKX(7) = 4
      CMN_ZNTPKX(8) = 1
      CMN_ZNTPKX(9) = 2
      CMN_ZNTPKX(10) = 3
      CMN_ZNTPKX(11) = 4
      CMN_ZNTPKX(12) = 1
      CMN_ZNTPKX(13) = 2
      CMN_ZNTPKX(14) = 3
      CMN_ZNTPKX(15) = 4
      CMN_ZNTPKX(16) = 1
      DO 106 IDX_K = 1, 2048
         A_BLOCK(IDX_K) = 0
  106 CONTINUE
      A_BLOCK(1) = 1
      A_BLOCK(2) = 2
      A_BLOCK(3) = 3
      A_BLOCK(4) = 4
      A_BLOCK(5) = 1
      A_BLOCK(6) = 2
      A_BLOCK(7) = 3
      A_BLOCK(8) = 4
      A_BLOCK(9) = 1
      A_BLOCK(10) = 2
      A_BLOCK(11) = 3
      A_BLOCK(12) = 4
      A_BLOCK(13) = 1
      A_BLOCK(14) = 2
      A_BLOCK(15) = 3
      A_BLOCK(16) = 4
      A_BLOCK(17) = 1
      A_BLOCK(18) = 2
      A_BLOCK(19) = 3
      A_BLOCK(20) = 4
      A_BLOCK(21) = 1
      A_BLOCK(22) = 2
      A_BLOCK(23) = 3
      A_BLOCK(24) = 4
      A_BLOCK(25) = 1
      A_BLOCK(26) = 2
      A_BLOCK(27) = 3
      A_BLOCK(28) = 4
      A_BLOCK(29) = 1
      A_BLOCK(30) = 2
      A_BLOCK(31) = 3
      A_BLOCK(32) = 4
      CALL DSMSG1(A_BLOCK)
      WRITE (6, 900) 1
      DO 107 IDX_K = 1, 2048
         IF (CMN_PACKX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'PACKX', IDX_K, CMN_PACKX(IDX_K)
         END IF
  107 CONTINUE
      DO 108 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  108 CONTINUE
      DO 109 IDX_K = 1, 2048
         IF (CMN_UNPAKX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'UNPAKX', IDX_K, CMN_UNPAKX(IDX_K)
         END IF
  109 CONTINUE
      DO 110 IDX_K = 1, 2048
         IF (CMN_ZBLPKX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ZBLPKX', IDX_K, CMN_ZBLPKX(IDX_K)
         END IF
  110 CONTINUE
      DO 111 IDX_K = 1, 2048
         IF (CMN_ZNTPKX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ZNTPKX', IDX_K, CMN_ZNTPKX(IDX_K)
         END IF
  111 CONTINUE
C     ---- CASE 2 ----
      DO 112 IDX_K = 1, 2048
         CMN_PACKX(IDX_K) = 0
  112 CONTINUE
      CMN_PACKX(1) = 1
      CMN_PACKX(2) = 2
      CMN_PACKX(3) = 3
      CMN_PACKX(4) = 4
      CMN_PACKX(5) = 1
      CMN_PACKX(6) = 2
      CMN_PACKX(7) = 3
      CMN_PACKX(8) = 4
      CMN_PACKX(9) = 1
      CMN_PACKX(10) = 2
      CMN_PACKX(11) = 3
      CMN_PACKX(12) = 4
      CMN_PACKX(13) = 1
      CMN_PACKX(14) = 2
      CMN_PACKX(15) = 3
      CMN_PACKX(16) = 4
      DO 113 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  113 CONTINUE
      CMN_SYSTEM(2) = 6
      CMN_SYSTEM(46) = 40030021
      CMN_SYSTEM(47) = 50060032
      CMN_SYSTEM(48) = 20090040
      CMN_SYSTEM(49) = 30120001
      CMN_SYSTEM(50) = 40150012
      CMN_SYSTEM(51) = 50180020
      CMN_SYSTEM(52) = 20210031
      CMN_SYSTEM(53) = 30240042
      CMN_SYSTEM(54) = 40270000
      DO 114 IDX_K = 1, 2048
         CMN_UNPAKX(IDX_K) = 0
  114 CONTINUE
      CMN_UNPAKX(1) = 1
      CMN_UNPAKX(2) = 2
      CMN_UNPAKX(3) = 3
      CMN_UNPAKX(4) = 4
      CMN_UNPAKX(5) = 1
      CMN_UNPAKX(6) = 2
      CMN_UNPAKX(7) = 3
      CMN_UNPAKX(8) = 4
      CMN_UNPAKX(9) = 1
      CMN_UNPAKX(10) = 2
      CMN_UNPAKX(11) = 3
      CMN_UNPAKX(12) = 4
      CMN_UNPAKX(13) = 1
      CMN_UNPAKX(14) = 2
      CMN_UNPAKX(15) = 3
      CMN_UNPAKX(16) = 4
      DO 115 IDX_K = 1, 2048
         CMN_ZBLPKX(IDX_K) = 0
  115 CONTINUE
      CMN_ZBLPKX(1) = 1
      CMN_ZBLPKX(2) = 2
      CMN_ZBLPKX(3) = 3
      CMN_ZBLPKX(4) = 4
      CMN_ZBLPKX(5) = 1
      CMN_ZBLPKX(6) = 2
      CMN_ZBLPKX(7) = 3
      CMN_ZBLPKX(8) = 4
      CMN_ZBLPKX(9) = 1
      CMN_ZBLPKX(10) = 2
      CMN_ZBLPKX(11) = 3
      CMN_ZBLPKX(12) = 4
      CMN_ZBLPKX(13) = 1
      CMN_ZBLPKX(14) = 2
      CMN_ZBLPKX(15) = 3
      CMN_ZBLPKX(16) = 4
      DO 116 IDX_K = 1, 2048
         CMN_ZNTPKX(IDX_K) = 0
  116 CONTINUE
      CMN_ZNTPKX(1) = 1
      CMN_ZNTPKX(2) = 2
      CMN_ZNTPKX(3) = 3
      CMN_ZNTPKX(4) = 4
      CMN_ZNTPKX(5) = 1
      CMN_ZNTPKX(6) = 2
      CMN_ZNTPKX(7) = 3
      CMN_ZNTPKX(8) = 4
      CMN_ZNTPKX(9) = 1
      CMN_ZNTPKX(10) = 2
      CMN_ZNTPKX(11) = 3
      CMN_ZNTPKX(12) = 4
      CMN_ZNTPKX(13) = 1
      CMN_ZNTPKX(14) = 2
      CMN_ZNTPKX(15) = 3
      CMN_ZNTPKX(16) = 4
      DO 117 IDX_K = 1, 2048
         A_BLOCK(IDX_K) = 0
  117 CONTINUE
      A_BLOCK(1) = 4
      A_BLOCK(2) = 1
      A_BLOCK(3) = 2
      A_BLOCK(4) = 3
      A_BLOCK(5) = 4
      A_BLOCK(6) = 1
      A_BLOCK(7) = 2
      A_BLOCK(8) = 3
      A_BLOCK(9) = 4
      A_BLOCK(10) = 1
      A_BLOCK(11) = 2
      A_BLOCK(12) = 3
      A_BLOCK(13) = 4
      A_BLOCK(14) = 1
      A_BLOCK(15) = 2
      A_BLOCK(16) = 3
      A_BLOCK(17) = 4
      A_BLOCK(18) = 1
      A_BLOCK(19) = 2
      A_BLOCK(20) = 3
      A_BLOCK(21) = 4
      A_BLOCK(22) = 1
      A_BLOCK(23) = 2
      A_BLOCK(24) = 3
      A_BLOCK(25) = 4
      A_BLOCK(26) = 1
      A_BLOCK(27) = 2
      A_BLOCK(28) = 3
      A_BLOCK(29) = 4
      A_BLOCK(30) = 1
      A_BLOCK(31) = 2
      A_BLOCK(32) = 3
      CALL DSMSG1(A_BLOCK)
      WRITE (6, 900) 2
      DO 118 IDX_K = 1, 2048
         IF (CMN_PACKX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'PACKX', IDX_K, CMN_PACKX(IDX_K)
         END IF
  118 CONTINUE
      DO 119 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  119 CONTINUE
      DO 120 IDX_K = 1, 2048
         IF (CMN_UNPAKX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'UNPAKX', IDX_K, CMN_UNPAKX(IDX_K)
         END IF
  120 CONTINUE
      DO 121 IDX_K = 1, 2048
         IF (CMN_ZBLPKX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ZBLPKX', IDX_K, CMN_ZBLPKX(IDX_K)
         END IF
  121 CONTINUE
      DO 122 IDX_K = 1, 2048
         IF (CMN_ZNTPKX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ZNTPKX', IDX_K, CMN_ZNTPKX(IDX_K)
         END IF
  122 CONTINUE
C     ---- CASE 3 ----
      DO 123 IDX_K = 1, 2048
         CMN_PACKX(IDX_K) = 0
  123 CONTINUE
      CMN_PACKX(1) = 4
      CMN_PACKX(2) = 1
      CMN_PACKX(3) = 2
      CMN_PACKX(4) = 3
      CMN_PACKX(5) = 4
      CMN_PACKX(6) = 1
      CMN_PACKX(7) = 2
      CMN_PACKX(8) = 3
      CMN_PACKX(9) = 4
      CMN_PACKX(10) = 1
      CMN_PACKX(11) = 2
      CMN_PACKX(12) = 3
      CMN_PACKX(13) = 4
      CMN_PACKX(14) = 1
      CMN_PACKX(15) = 2
      CMN_PACKX(16) = 3
      DO 124 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  124 CONTINUE
      CMN_SYSTEM(2) = 6
      CMN_SYSTEM(46) = 50030031
      CMN_SYSTEM(47) = 20060042
      CMN_SYSTEM(48) = 30090000
      CMN_SYSTEM(49) = 40120011
      CMN_SYSTEM(50) = 50150022
      CMN_SYSTEM(51) = 20180030
      CMN_SYSTEM(52) = 30210041
      CMN_SYSTEM(53) = 40240002
      CMN_SYSTEM(54) = 50270010
      DO 125 IDX_K = 1, 2048
         CMN_UNPAKX(IDX_K) = 0
  125 CONTINUE
      CMN_UNPAKX(1) = 4
      CMN_UNPAKX(2) = 1
      CMN_UNPAKX(3) = 2
      CMN_UNPAKX(4) = 3
      CMN_UNPAKX(5) = 4
      CMN_UNPAKX(6) = 1
      CMN_UNPAKX(7) = 2
      CMN_UNPAKX(8) = 3
      CMN_UNPAKX(9) = 4
      CMN_UNPAKX(10) = 1
      CMN_UNPAKX(11) = 2
      CMN_UNPAKX(12) = 3
      CMN_UNPAKX(13) = 4
      CMN_UNPAKX(14) = 1
      CMN_UNPAKX(15) = 2
      CMN_UNPAKX(16) = 3
      DO 126 IDX_K = 1, 2048
         CMN_ZBLPKX(IDX_K) = 0
  126 CONTINUE
      CMN_ZBLPKX(1) = 4
      CMN_ZBLPKX(2) = 1
      CMN_ZBLPKX(3) = 2
      CMN_ZBLPKX(4) = 3
      CMN_ZBLPKX(5) = 4
      CMN_ZBLPKX(6) = 1
      CMN_ZBLPKX(7) = 2
      CMN_ZBLPKX(8) = 3
      CMN_ZBLPKX(9) = 4
      CMN_ZBLPKX(10) = 1
      CMN_ZBLPKX(11) = 2
      CMN_ZBLPKX(12) = 3
      CMN_ZBLPKX(13) = 4
      CMN_ZBLPKX(14) = 1
      CMN_ZBLPKX(15) = 2
      CMN_ZBLPKX(16) = 3
      DO 127 IDX_K = 1, 2048
         CMN_ZNTPKX(IDX_K) = 0
  127 CONTINUE
      CMN_ZNTPKX(1) = 4
      CMN_ZNTPKX(2) = 1
      CMN_ZNTPKX(3) = 2
      CMN_ZNTPKX(4) = 3
      CMN_ZNTPKX(5) = 4
      CMN_ZNTPKX(6) = 1
      CMN_ZNTPKX(7) = 2
      CMN_ZNTPKX(8) = 3
      CMN_ZNTPKX(9) = 4
      CMN_ZNTPKX(10) = 1
      CMN_ZNTPKX(11) = 2
      CMN_ZNTPKX(12) = 3
      CMN_ZNTPKX(13) = 4
      CMN_ZNTPKX(14) = 1
      CMN_ZNTPKX(15) = 2
      CMN_ZNTPKX(16) = 3
      DO 128 IDX_K = 1, 2048
         A_BLOCK(IDX_K) = 0
  128 CONTINUE
      A_BLOCK(1) = 3
      A_BLOCK(2) = 4
      A_BLOCK(3) = 1
      A_BLOCK(4) = 2
      A_BLOCK(5) = 3
      A_BLOCK(6) = 4
      A_BLOCK(7) = 1
      A_BLOCK(8) = 2
      A_BLOCK(9) = 3
      A_BLOCK(10) = 4
      A_BLOCK(11) = 1
      A_BLOCK(12) = 2
      A_BLOCK(13) = 3
      A_BLOCK(14) = 4
      A_BLOCK(15) = 1
      A_BLOCK(16) = 2
      A_BLOCK(17) = 3
      A_BLOCK(18) = 4
      A_BLOCK(19) = 1
      A_BLOCK(20) = 2
      A_BLOCK(21) = 3
      A_BLOCK(22) = 4
      A_BLOCK(23) = 1
      A_BLOCK(24) = 2
      A_BLOCK(25) = 3
      A_BLOCK(26) = 4
      A_BLOCK(27) = 1
      A_BLOCK(28) = 2
      A_BLOCK(29) = 3
      A_BLOCK(30) = 4
      A_BLOCK(31) = 1
      A_BLOCK(32) = 2
      CALL DSMSG1(A_BLOCK)
      WRITE (6, 900) 3
      DO 129 IDX_K = 1, 2048
         IF (CMN_PACKX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'PACKX', IDX_K, CMN_PACKX(IDX_K)
         END IF
  129 CONTINUE
      DO 130 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  130 CONTINUE
      DO 131 IDX_K = 1, 2048
         IF (CMN_UNPAKX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'UNPAKX', IDX_K, CMN_UNPAKX(IDX_K)
         END IF
  131 CONTINUE
      DO 132 IDX_K = 1, 2048
         IF (CMN_ZBLPKX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ZBLPKX', IDX_K, CMN_ZBLPKX(IDX_K)
         END IF
  132 CONTINUE
      DO 133 IDX_K = 1, 2048
         IF (CMN_ZNTPKX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ZNTPKX', IDX_K, CMN_ZNTPKX(IDX_K)
         END IF
  133 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
