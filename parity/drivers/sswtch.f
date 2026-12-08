      PROGRAM SSWTDR
C     Auto-generated bit-exact parity driver for SSWTCH (Rusty Etch).
      INTEGER CMN_SEM(2048)
      COMMON /SEM/ CMN_SEM
      INTEGER CMN_SYSTEM(2048)
      COMMON /SYSTEM/ CMN_SYSTEM
      INTEGER CMN_XLINK(2048)
      COMMON /XLINK/ CMN_XLINK
      INTEGER A_NBIT
      INTEGER A_L
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_SEM(IDX_K) = 0
  101 CONTINUE
      CMN_SEM(1) = 2
      CMN_SEM(2) = 3
      CMN_SEM(3) = 4
      CMN_SEM(4) = 1
      CMN_SEM(5) = 2
      CMN_SEM(6) = 3
      CMN_SEM(7) = 4
      CMN_SEM(8) = 1
      CMN_SEM(9) = 2
      CMN_SEM(10) = 3
      CMN_SEM(11) = 4
      CMN_SEM(12) = 1
      CMN_SEM(13) = 2
      CMN_SEM(14) = 3
      CMN_SEM(15) = 4
      CMN_SEM(16) = 1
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
         CMN_XLINK(IDX_K) = 0
  103 CONTINUE
      CMN_XLINK(1) = 2
      CMN_XLINK(2) = 3
      CMN_XLINK(3) = 4
      CMN_XLINK(4) = 1
      CMN_XLINK(5) = 2
      CMN_XLINK(6) = 3
      CMN_XLINK(7) = 4
      CMN_XLINK(8) = 1
      CMN_XLINK(9) = 2
      CMN_XLINK(10) = 3
      CMN_XLINK(11) = 4
      CMN_XLINK(12) = 1
      CMN_XLINK(13) = 2
      CMN_XLINK(14) = 3
      CMN_XLINK(15) = 4
      CMN_XLINK(16) = 1
      A_NBIT = 2
      A_L = 3
      CALL SSWTCH(A_NBIT, A_L)
      WRITE (6, 900) 1
      WRITE (6, 908) 'L', 1, A_L
      DO 104 IDX_K = 1, 2048
         IF (CMN_SEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SEM', IDX_K, CMN_SEM(IDX_K)
         END IF
  104 CONTINUE
      DO 105 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  105 CONTINUE
      DO 106 IDX_K = 1, 2048
         IF (CMN_XLINK(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'XLINK', IDX_K, CMN_XLINK(IDX_K)
         END IF
  106 CONTINUE
C     ---- CASE 2 ----
      DO 107 IDX_K = 1, 2048
         CMN_SEM(IDX_K) = 0
  107 CONTINUE
      CMN_SEM(1) = 1
      CMN_SEM(2) = 2
      CMN_SEM(3) = 3
      CMN_SEM(4) = 4
      CMN_SEM(5) = 1
      CMN_SEM(6) = 2
      CMN_SEM(7) = 3
      CMN_SEM(8) = 4
      CMN_SEM(9) = 1
      CMN_SEM(10) = 2
      CMN_SEM(11) = 3
      CMN_SEM(12) = 4
      CMN_SEM(13) = 1
      CMN_SEM(14) = 2
      CMN_SEM(15) = 3
      CMN_SEM(16) = 4
      DO 108 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  108 CONTINUE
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
      DO 109 IDX_K = 1, 2048
         CMN_XLINK(IDX_K) = 0
  109 CONTINUE
      CMN_XLINK(1) = 1
      CMN_XLINK(2) = 2
      CMN_XLINK(3) = 3
      CMN_XLINK(4) = 4
      CMN_XLINK(5) = 1
      CMN_XLINK(6) = 2
      CMN_XLINK(7) = 3
      CMN_XLINK(8) = 4
      CMN_XLINK(9) = 1
      CMN_XLINK(10) = 2
      CMN_XLINK(11) = 3
      CMN_XLINK(12) = 4
      CMN_XLINK(13) = 1
      CMN_XLINK(14) = 2
      CMN_XLINK(15) = 3
      CMN_XLINK(16) = 4
      A_NBIT = 0
      A_L = 0
      CALL SSWTCH(A_NBIT, A_L)
      WRITE (6, 900) 2
      WRITE (6, 908) 'L', 1, A_L
      DO 110 IDX_K = 1, 2048
         IF (CMN_SEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SEM', IDX_K, CMN_SEM(IDX_K)
         END IF
  110 CONTINUE
      DO 111 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  111 CONTINUE
      DO 112 IDX_K = 1, 2048
         IF (CMN_XLINK(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'XLINK', IDX_K, CMN_XLINK(IDX_K)
         END IF
  112 CONTINUE
C     ---- CASE 3 ----
      DO 113 IDX_K = 1, 2048
         CMN_SEM(IDX_K) = 0
  113 CONTINUE
      CMN_SEM(1) = 4
      CMN_SEM(2) = 1
      CMN_SEM(3) = 2
      CMN_SEM(4) = 3
      CMN_SEM(5) = 4
      CMN_SEM(6) = 1
      CMN_SEM(7) = 2
      CMN_SEM(8) = 3
      CMN_SEM(9) = 4
      CMN_SEM(10) = 1
      CMN_SEM(11) = 2
      CMN_SEM(12) = 3
      CMN_SEM(13) = 4
      CMN_SEM(14) = 1
      CMN_SEM(15) = 2
      CMN_SEM(16) = 3
      DO 114 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  114 CONTINUE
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
      DO 115 IDX_K = 1, 2048
         CMN_XLINK(IDX_K) = 0
  115 CONTINUE
      CMN_XLINK(1) = 4
      CMN_XLINK(2) = 1
      CMN_XLINK(3) = 2
      CMN_XLINK(4) = 3
      CMN_XLINK(5) = 4
      CMN_XLINK(6) = 1
      CMN_XLINK(7) = 2
      CMN_XLINK(8) = 3
      CMN_XLINK(9) = 4
      CMN_XLINK(10) = 1
      CMN_XLINK(11) = 2
      CMN_XLINK(12) = 3
      CMN_XLINK(13) = 4
      CMN_XLINK(14) = 1
      CMN_XLINK(15) = 2
      CMN_XLINK(16) = 3
      A_NBIT = -2
      A_L = -1
      CALL SSWTCH(A_NBIT, A_L)
      WRITE (6, 900) 3
      WRITE (6, 908) 'L', 1, A_L
      DO 116 IDX_K = 1, 2048
         IF (CMN_SEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SEM', IDX_K, CMN_SEM(IDX_K)
         END IF
  116 CONTINUE
      DO 117 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  117 CONTINUE
      DO 118 IDX_K = 1, 2048
         IF (CMN_XLINK(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'XLINK', IDX_K, CMN_XLINK(IDX_K)
         END IF
  118 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
